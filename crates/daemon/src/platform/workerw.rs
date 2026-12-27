use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::core::{w, BOOL, Error, PCWSTR, Result};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, ScreenToClient, HBRUSH, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, FindWindowExW, FindWindowW,
    GetSystemMetrics, GetWindowLongPtrW, IsWindow, LoadCursorW, LoadIconW, PostQuitMessage,
    RegisterClassExW, SendMessageTimeoutW, SetLayeredWindowAttributes, SetParent,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, UnregisterClassW, CS_HREDRAW, CS_VREDRAW,
    GWL_STYLE, HICON, IDC_ARROW, LWA_ALPHA, SM_CXSCREEN, SM_CYSCREEN, SMTO_NORMAL,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
    WINDOW_EX_STYLE, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_ERASEBKGND, WM_PAINT, WM_SIZE,
    WNDCLASSEXW, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    WS_VISIBLE,
};

const PROGMAN_SPAWN_WORKERW_MSG: u32 = 0x052C;
const WINDOW_CLASS_NAME: PCWSTR = w!("OrenWallpaperHost");
const WINDOW_TITLE: PCWSTR = w!("Oren Wallpaper Host");

static PENDING_RESIZE: AtomicBool = AtomicBool::new(false);
static PENDING_WIDTH: AtomicU32 = AtomicU32::new(0);
static PENDING_HEIGHT: AtomicU32 = AtomicU32::new(0);

/// Which desktop shell hierarchy was detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostStrategy {
    /// Classic Windows 10 / Windows 11 <= 23H2 layout:
    /// top-level `WorkerW` sibling immediately after the window containing `SHELLDLL_DefView`.
    ClassicWorkerW { workerw: HWND },
    /// Windows 11 24H2+ raised-desktop layout:
    /// `SHELLDLL_DefView` and `WorkerW` are both children inside `Progman`.
    ProgmanChild {
        progman: HWND,
        shelldll_defview: HWND,
    },
}

/// Owns the borderless wallpaper host window and its Win32 resources.
pub struct WorkerWHost {
    hwnd: HWND,
    hinstance: HINSTANCE,
    width: u32,
    height: u32,
    strategy: HostStrategy,
}

impl WorkerWHost {
    /// Spawns/locates the desktop background layer behind desktop icons, creates a
    /// borderless window covering the primary monitor, and attaches it.
    pub fn create_and_attach() -> Result<Self> {
        let strategy = find_desktop_host()?;
        let hinstance = unsafe { HINSTANCE::from(GetModuleHandleW(None)?) };

        let app_icon =
            unsafe { LoadIconW(Some(hinstance), PCWSTR(1 as *const u16)) }.unwrap_or(HICON::default());

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance,
            hIcon: app_icon,
            hIconSm: app_icon,
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW)? },
            hbrBackground: HBRUSH::default(),
            lpszClassName: WINDOW_CLASS_NAME,
            ..Default::default()
        };

        let atom = unsafe { RegisterClassExW(&wc) };
        if atom == 0 {
            return Err(Error::from_thread());
        }

        let width = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1);
        let height = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(1);

        let ex_style = match strategy {
            HostStrategy::ClassicWorkerW { .. } => WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            // On Win11 24H2+, Progman uses WS_EX_NOREDIRECTIONBITMAP and SHELLDLL_DefView
            // is a layered window; a layered child with alpha=255 sandwiched directly below
            // SHELLDLL_DefView lets DXGI/wgpu present reliably behind desktop icons.
            HostStrategy::ProgmanChild { .. } => {
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED
            }
        };

        let hwnd = match unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(ex_style.0),
                WINDOW_CLASS_NAME,
                WINDOW_TITLE,
                WS_POPUP,
                0,
                0,
                width,
                height,
                None,
                None,
                Some(hinstance),
                None,
            )
        } {
            Ok(h) => h,
            Err(err) => {
                unsafe {
                    let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(hinstance));
                }
                return Err(err);
            }
        };

        if let Err(err) = attach_to_host(hwnd, strategy, width, height) {
            unsafe {
                let _ = DestroyWindow(hwnd);
                let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(hinstance));
            }
            return Err(err);
        }

        // Clear any initial resize notification emitted during SetWindowPos.
        PENDING_RESIZE.store(false, Ordering::Release);

        Ok(Self {
            hwnd,
            hinstance,
            width: width as u32,
            height: height as u32,
            strategy,
        })
    }

    /// Returns the native window handle for the wallpaper host window.
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// Returns the module instance handle owning the window class.
    pub fn hinstance(&self) -> HINSTANCE {
        self.hinstance
    }

    /// Returns the current host window dimensions `(width, height)`.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Returns the desktop attachment strategy that was used.
    pub fn strategy(&self) -> HostStrategy {
        self.strategy
    }

    /// Consumes any pending `WM_SIZE` update reported by the window procedure.
    pub fn take_pending_resize(&mut self) -> Option<(u32, u32)> {
        if !PENDING_RESIZE.swap(false, Ordering::AcqRel) {
            return None;
        }
        let width = PENDING_WIDTH.load(Ordering::Acquire);
        let height = PENDING_HEIGHT.load(Ordering::Acquire);
        if width == 0 || height == 0 {
            return None;
        }
        self.width = width;
        self.height = height;
        Some((width, height))
    }
}

impl Drop for WorkerWHost {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() && IsWindow(Some(self.hwnd)).as_bool() {
                let _ = DestroyWindow(self.hwnd);
            }
            let _ = UnregisterClassW(WINDOW_CLASS_NAME, Some(self.hinstance));
        }
    }
}

/// Sends `0x052C` to `Progman` and locates the window layer directly behind desktop icons.
pub fn find_desktop_host() -> Result<HostStrategy> {
    let progman = unsafe { FindWindowW(w!("Progman"), None)? };

    // Instruct Explorer to spawn the WorkerW layer behind desktop icons.
    let mut result: usize = 0;
    let send_ok = unsafe {
        SendMessageTimeoutW(
            progman,
            PROGMAN_SPAWN_WORKERW_MSG,
            WPARAM(0xD),
            LPARAM(0x1),
            SMTO_NORMAL,
            1000,
            Some(&mut result),
        )
    };
    if send_ok.0 == 0 {
        return Err(Error::from_thread());
    }

    // 1. Windows 11 24H2+ raised-desktop layout:
    //    After 0x052C, Progman hosts both SHELLDLL_DefView and a child WorkerW directly
    //    beneath it. Check this first so we never latch onto an unrelated top-level WorkerW.
    if let Ok(shelldll) =
        unsafe { FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None) }
    {
        if !shelldll.is_invalid() {
            let child_workerw =
                unsafe { FindWindowExW(Some(progman), Some(shelldll), w!("WorkerW"), None) };
            if matches!(child_workerw, Ok(w) if !w.is_invalid()) {
                return Ok(HostStrategy::ProgmanChild {
                    progman,
                    shelldll_defview: shelldll,
                });
            }
        }
    }

    // 2. Classic layout (Windows 10 / Windows 11 <= 23H2):
    //    Enumerate top-level windows to locate the sibling WorkerW immediately after
    //    the window containing SHELLDLL_DefView.
    let mut found_workerw = HWND::default();
    let lparam = LPARAM((&mut found_workerw as *mut HWND) as isize);
    unsafe {
        let _ = EnumWindows(Some(enum_windows_find_workerw), lparam);
    }
    if !found_workerw.is_invalid() {
        return Ok(HostStrategy::ClassicWorkerW {
            workerw: found_workerw,
        });
    }

    Err(Error::from_thread())
}

fn attach_to_host(hwnd: HWND, strategy: HostStrategy, width: i32, height: i32) -> Result<()> {
    let (parent, insert_after, is_layered) = match strategy {
        HostStrategy::ClassicWorkerW { workerw } => (workerw, None, false),
        HostStrategy::ProgmanChild {
            progman,
            shelldll_defview,
        } => (progman, Some(shelldll_defview), true),
    };

    if is_layered {
        unsafe {
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
        }
    }

    // Attach as child of the target desktop host window.
    unsafe {
        SetParent(hwnd, Some(parent))?;
    }

    // Convert the popup window to a child window cleanly.
    let current_style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    let new_style = (current_style & !WS_POPUP.0) | WS_CHILD.0 | WS_VISIBLE.0;
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_STYLE, new_style as isize);
    }

    // Translate primary monitor origin (0, 0) into parent client coordinates so alignment
    // stays exact on multi-monitor virtual desktops with negative offsets.
    let mut origin = POINT { x: 0, y: 0 };
    let _ = unsafe { ScreenToClient(parent, &mut origin) };

    let mut flags = SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE;
    if insert_after.is_none() {
        flags |= SWP_NOZORDER;
    }

    unsafe {
        SetWindowPos(hwnd, insert_after, origin.x, origin.y, width, height, flags)?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }

    Ok(())
}

unsafe extern "system" fn enum_windows_find_workerw(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let has_defview = FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), None)
        .map(|h| !h.is_invalid())
        .unwrap_or(false);

    if has_defview {
        if let Ok(sibling_workerw) = FindWindowExW(None, Some(hwnd), w!("WorkerW"), None) {
            if !sibling_workerw.is_invalid() {
                let target = lparam.0 as *mut HWND;
                *target = sibling_workerw;
                return BOOL(0); // stop enumeration
            }
        }
    }

    BOOL(1) // continue enumeration
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            // Validate the update region without issuing GDI draws; wgpu owns presentation.
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_SIZE => {
            let width = (lparam.0 & 0xFFFF) as u32;
            let height = ((lparam.0 >> 16) & 0xFFFF) as u32;
            if width > 0 && height > 0 {
                PENDING_WIDTH.store(width, Ordering::Release);
                PENDING_HEIGHT.store(height, Ordering::Release);
                PENDING_RESIZE.store(true, Ordering::Release);
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            // Primary monitor resolution changed; resize host window to match (triggers WM_SIZE).
            let width = (lparam.0 & 0xFFFF) as i32;
            let height = ((lparam.0 >> 16) & 0xFFFF) as i32;
            if width > 0 && height > 0 {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

mod ipc;
mod platform;
mod renderer;
mod video;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use oren_shared::{
    load_config, save_config, IpcCommand, IpcResponse, OrenConfig,
    WallpaperMode as SharedWallpaperMode,
};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, PostMessageW, TranslateMessage, MSG, PM_REMOVE, WM_CLOSE,
    WM_QUIT,
};

use ipc::IpcServer;
use platform::workerw::{HostStrategy, WorkerWHost};
use renderer::{FrameStatus, Renderer, WallpaperMode};
use video::VideoDecoder;

const CTRL_C_EVENT: u32 = 0;
const CTRL_BREAK_EVENT: u32 = 1;
const CTRL_CLOSE_EVENT: u32 = 2;

static HOST_HWND: AtomicIsize = AtomicIsize::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(
        handler_routine: Option<unsafe extern "system" fn(ctrl_type: u32) -> i32>,
        add: i32,
    ) -> i32;
}

unsafe extern "system" fn console_ctrl_handler(ctrl_type: u32) -> i32 {
    match ctrl_type {
        CTRL_C_EVENT | CTRL_BREAK_EVENT | CTRL_CLOSE_EVENT => {
            let raw = HOST_HWND.load(Ordering::Acquire);
            if raw != 0 {
                let hwnd = HWND(raw as *mut core::ffi::c_void);
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            1
        }
        _ => 0,
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("oren-daemon error: {err}");
        std::process::exit(1);
    }
}

fn effective_fps_cap(config: &OrenConfig) -> Option<u32> {
    if config.fps_cap > 0 {
        Some(config.fps_cap)
    } else {
        config.fps_limit.filter(|&f| f > 0)
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut config: OrenConfig = load_config();
    if let Some(cli_video) = std::env::args_os().nth(1).map(PathBuf::from) {
        config.mode = SharedWallpaperMode::Video {
            path: cli_video.to_string_lossy().into_owned(),
        };
    }

    // Declare `host` before `renderer` so Rust drops `renderer` (DX12 surface/swapchain)
    // while the native HWND is still valid.
    let mut host = WorkerWHost::create_and_attach()?;
    HOST_HWND.store(host.hwnd().0 as isize, Ordering::Release);

    unsafe {
        SetConsoleCtrlHandler(Some(console_ctrl_handler), 1);
    }

    match host.strategy() {
        HostStrategy::ClassicWorkerW { workerw } => {
            println!("Attached to classic WorkerW ({workerw:?})");
        }
        HostStrategy::ProgmanChild {
            progman,
            shelldll_defview,
        } => {
            println!(
                "Attached to Progman ({progman:?}) behind SHELLDLL_DefView ({shelldll_defview:?})"
            );
        }
    }

    let (width, height) = host.size();
    let mut renderer = unsafe {
        Renderer::new(
            host.hwnd().0 as isize,
            host.hinstance().0 as isize,
            width,
            height,
        )?
    };
    renderer.set_display_options(config.framing, config.rotation);

    println!(
        "Renderer ready: {} ({:?}) @ {}x{}",
        renderer.adapter_name(),
        renderer.backend(),
        width,
        height
    );

    let mut decoder: Option<VideoDecoder> = None;
    if let Err(err) = apply_mode(&config.mode, config.speed, &mut renderer, &mut decoder) {
        eprintln!("Failed to load configured wallpaper ({err}); falling back to shader.");
        config.mode = SharedWallpaperMode::Shader;
        renderer.set_shader_mode();
    }

    let ipc = IpcServer::start()?;
    println!("IPC listening on {}", oren_shared::PIPE_NAME);
    println!("Oren wallpaper host running. Press Ctrl+C to exit.");

    let mut last_tick = Instant::now();
    let mut shader_time = 0.0f32;
    let mut msg = MSG::default();

    'main: loop {
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                break 'main;
            }
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        while let Some(req) = ipc.poll() {
            match req.command {
                IpcCommand::GetStatus => {
                    let _ = req.reply.send(IpcResponse::Status {
                        mode: config.mode.clone(),
                        paused: config.paused,
                    });
                }
                IpcCommand::SetPaused(paused) => {
                    config.paused = paused;
                    let _ = save_config(&config);
                    let _ = req.reply.send(IpcResponse::Ok);
                }
                IpcCommand::ApplyDisplay {
                    framing,
                    rotation,
                    speed,
                    fps_cap,
                } => {
                    config.framing = framing;
                    config.rotation = rotation;
                    config.speed = speed.clamp(0.1, 4.0);
                    config.fps_cap = fps_cap;
                    renderer.set_display_options(config.framing, config.rotation);
                    if let Some(dec) = decoder.as_mut() {
                        dec.set_speed(config.speed);
                    }
                    let _ = save_config(&config);
                    let _ = renderer.render(shader_time);
                    let _ = req.reply.send(IpcResponse::Ok);
                }
                IpcCommand::SetMode(new_mode) => {
                    match apply_mode(&new_mode, config.speed, &mut renderer, &mut decoder) {
                        Ok(()) => {
                            config.mode = new_mode;
                            if let Err(err) = save_config(&config) {
                                eprintln!("Failed to save config: {err}");
                            }
                            let _ = req.reply.send(IpcResponse::Ok);
                        }
                        Err(err) => {
                            let _ = req.reply.send(IpcResponse::Error(err));
                        }
                    }
                }
                IpcCommand::ReloadConfig => {
                    let reloaded = load_config();
                    renderer.set_display_options(reloaded.framing, reloaded.rotation);
                    let mode_changed = reloaded.mode != config.mode;
                    if mode_changed {
                        match apply_mode(&reloaded.mode, reloaded.speed, &mut renderer, &mut decoder)
                        {
                            Ok(()) => {
                                config = reloaded;
                                let _ = req.reply.send(IpcResponse::Ok);
                            }
                            Err(err) => {
                                let _ = req.reply.send(IpcResponse::Error(err));
                            }
                        }
                    } else {
                        if let Some(dec) = decoder.as_mut() {
                            dec.set_speed(reloaded.speed);
                        }
                        config = reloaded;
                        let _ = renderer.render(shader_time);
                        let _ = req.reply.send(IpcResponse::Ok);
                    }
                }
                IpcCommand::Shutdown => {
                    let _ = req.reply.send(IpcResponse::Ok);
                    break 'main;
                }
            }
        }

        let mut resized = false;
        if let Some((new_w, new_h)) = host.take_pending_resize() {
            renderer.resize(new_w, new_h);
            resized = true;
        }

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f32().min(0.1);
        last_tick = now;

        if config.paused {
            if resized {
                let _ = renderer.render(shader_time);
            } else {
                std::thread::sleep(Duration::from_millis(50));
            }
            continue;
        }

        match renderer.mode() {
            WallpaperMode::Video => {
                if let Some(dec) = decoder.as_mut() {
                    let due = dec.next_frame_due();
                    if now >= due {
                        match dec.read_next_frame(|frame| renderer.upload_video_frame(&frame)) {
                            Ok(_) => {
                                let status = renderer.render(0.0);
                                if status == FrameStatus::Skipped {
                                    std::thread::sleep(Duration::from_millis(16));
                                }
                            }
                            Err(err) => {
                                eprintln!("Video decode error ({err}); switching to shader.");
                                decoder = None;
                                renderer.set_shader_mode();
                                config.mode = SharedWallpaperMode::Shader;
                            }
                        }
                    } else if resized {
                        let _ = renderer.render(0.0);
                    } else {
                        let sleep_for = due
                            .saturating_duration_since(now)
                            .min(Duration::from_millis(8));
                        std::thread::sleep(sleep_for);
                    }
                }
            }
            WallpaperMode::Shader => {
                shader_time += dt * config.speed.clamp(0.1, 4.0);
                let frame_start = Instant::now();
                let status = renderer.render(shader_time);
                if status == FrameStatus::Skipped {
                    std::thread::sleep(Duration::from_millis(16));
                } else if let Some(fps) = effective_fps_cap(&config) {
                    let target = Duration::from_secs_f64(1.0 / fps as f64);
                    if let Some(rem) = target.checked_sub(frame_start.elapsed()) {
                        std::thread::sleep(rem);
                    }
                }
            }
        }
    }

    drop(ipc);
    drop(decoder);
    drop(renderer);
    HOST_HWND.store(0, Ordering::Release);
    unsafe {
        SetConsoleCtrlHandler(Some(console_ctrl_handler), 0);
    }
    drop(host);
    println!("Oren wallpaper host exited cleanly.");
    Ok(())
}

fn apply_mode(
    mode: &SharedWallpaperMode,
    speed: f32,
    renderer: &mut Renderer,
    decoder: &mut Option<VideoDecoder>,
) -> Result<(), String> {
    match mode {
        SharedWallpaperMode::Shader => {
            *decoder = None;
            renderer.set_shader_mode();
            println!("Mode switched: live WGSL shader");
            Ok(())
        }
        SharedWallpaperMode::Video { path } => {
            let mut dec = VideoDecoder::open(Path::new(path)).map_err(|e| e.to_string())?;
            dec.set_speed(speed);
            renderer.enable_video_mode(dec.width(), dec.height());
            dec.read_next_frame(|frame| renderer.upload_video_frame(&frame))
                .map_err(|e| e.to_string())?;
            let _ = renderer.render(0.0);
            println!(
                "Mode switched: video {} ({}x{} @ {:.2} FPS)",
                path,
                dec.width(),
                dec.height(),
                dec.fps()
            );
            *decoder = Some(dec);
            Ok(())
        }
    }
}

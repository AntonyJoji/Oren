use std::fs::OpenOptions;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use oren_shared::{IpcCommand, IpcResponse, PIPE_NAME};
use windows::core::{Error, HSTRING};
use windows::Win32::Foundation::{CloseHandle, ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_WAIT,
};

const PIPE_BUFFER_SIZE: u32 = 4096;
const MAX_PIPE_INSTANCES: u32 = 4;
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

/// Incoming IPC command paired with a one-shot reply channel.
pub struct IpcRequest {
    pub command: IpcCommand,
    pub reply: mpsc::Sender<IpcResponse>,
}

/// Owns the background named-pipe listener thread for `\\.\pipe\oren`.
pub struct IpcServer {
    receiver: mpsc::Receiver<IpcRequest>,
    shutdown: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl IpcServer {
    /// Starts listening on `\\.\pipe\oren` on a dedicated background thread.
    pub fn start() -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let shutdown = Arc::new(AtomicBool::new(false));
        let shutdown_flag = Arc::clone(&shutdown);

        let handle = thread::Builder::new()
            .name("oren-ipc".to_string())
            .spawn(move || server_loop(tx, shutdown_flag))?;

        Ok(Self {
            receiver: rx,
            shutdown,
            thread: Some(handle),
        })
    }

    /// Non-blocking poll for the next pending IPC request.
    pub fn poll(&self) -> Option<IpcRequest> {
        self.receiver.try_recv().ok()
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        // Open a dummy handle to wake a blocked ConnectNamedPipe call immediately.
        let _ = OpenOptions::new().read(true).write(true).open(PIPE_NAME);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn server_loop(tx: mpsc::Sender<IpcRequest>, shutdown: Arc<AtomicBool>) {
    let pipe_name = HSTRING::from(PIPE_NAME);

    while !shutdown.load(Ordering::Acquire) {
        let pipe = unsafe {
            CreateNamedPipeW(
                &pipe_name,
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                MAX_PIPE_INSTANCES,
                PIPE_BUFFER_SIZE,
                PIPE_BUFFER_SIZE,
                0,
                None,
            )
        };

        if pipe == INVALID_HANDLE_VALUE {
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        let connected = match unsafe { ConnectNamedPipe(pipe, None) } {
            Ok(()) => true,
            Err(err) => err == Error::from(ERROR_PIPE_CONNECTED),
        };

        if !connected || shutdown.load(Ordering::Acquire) {
            unsafe {
                let _ = CloseHandle(pipe);
            }
            if shutdown.load(Ordering::Acquire) {
                break;
            }
            continue;
        }

        let should_stop = handle_client(pipe, &tx);

        unsafe {
            let _ = FlushFileBuffers(pipe);
            let _ = DisconnectNamedPipe(pipe);
            let _ = CloseHandle(pipe);
        }

        if should_stop {
            shutdown.store(true, Ordering::Release);
            break;
        }
    }
}

fn handle_client(pipe: HANDLE, tx: &mpsc::Sender<IpcRequest>) -> bool {
    let line = match read_line(pipe) {
        Some(line) if !line.trim().is_empty() => line,
        _ => return false,
    };

    let response = match IpcCommand::from_json_line(&line) {
        Ok(command) => {
            let is_shutdown = matches!(command, IpcCommand::Shutdown);
            let (reply_tx, reply_rx) = mpsc::channel();
            if tx.send(IpcRequest { command, reply: reply_tx }).is_err() {
                write_response(pipe, &IpcResponse::Error("daemon shutting down".into()));
                return true;
            }
            let resp = reply_rx
                .recv_timeout(REPLY_TIMEOUT)
                .unwrap_or_else(|_| IpcResponse::Error("daemon timed out".into()));
            write_response(pipe, &resp);
            return is_shutdown;
        }
        Err(err) => IpcResponse::Error(format!("invalid command: {err}")),
    };

    write_response(pipe, &response);
    false
}

fn read_line(pipe: HANDLE) -> Option<String> {
    let mut data = Vec::with_capacity(256);
    let mut chunk = [0u8; 512];

    while data.len() < MAX_REQUEST_BYTES {
        let mut bytes_read = 0u32;
        let ok = unsafe { ReadFile(pipe, Some(&mut chunk), Some(&mut bytes_read), None) }.is_ok();
        if !ok || bytes_read == 0 {
            break;
        }
        let slice = &chunk[..bytes_read as usize];
        if let Some(pos) = slice.iter().position(|&b| b == b'\n') {
            data.extend_from_slice(&slice[..pos]);
            break;
        }
        data.extend_from_slice(slice);
    }

    String::from_utf8(data).ok()
}

fn write_response(pipe: HANDLE, response: &IpcResponse) {
    let Ok(payload) = response.to_json_line() else {
        return;
    };

    let mut written = 0usize;
    while written < payload.len() {
        let mut bytes_written = 0u32;
        let ok = unsafe {
            WriteFile(
                pipe,
                Some(&payload[written..]),
                Some(&mut bytes_written),
                None,
            )
        }
        .is_ok();
        if !ok || bytes_written == 0 {
            break;
        }
        written += bytes_written as usize;
    }
}

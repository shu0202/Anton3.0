//! Runs other programs so that the user can stop them at any time.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The message of a job that the user stopped. The UI does not show it as an error.
pub const STOPPED: &str = "stopped";

/// Holds the stop signal of each job that is not finished.
#[derive(Default)]
pub struct Jobs(Mutex<Vec<Arc<AtomicBool>>>);

impl Jobs {
    pub fn start(&self) -> Arc<AtomicBool> {
        let signal = Arc::new(AtomicBool::new(false));
        let mut jobs = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // Only this list still holds the signal of a finished job.
        jobs.retain(|job| Arc::strong_count(job) > 1);
        jobs.push(signal.clone());
        signal
    }

    pub fn stop_all(&self) {
        for job in self.0.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            job.store(true, Ordering::Relaxed);
        }
    }
}

pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Stops the program if its owner returns early.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn spawn(command: &mut Command) -> Result<Running, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let name = command.get_program().to_string_lossy().into_owned();
    command.spawn().map(Running).map_err(|e| format!("Could not start {name}: {e}"))
}

fn read_all(mut source: impl Read + Send + 'static) -> JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = source.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

fn wait(child: &mut Running, stop: &AtomicBool) -> Result<Option<i32>, String> {
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(STOPPED.into());
        }
        if let Some(status) = child.0.try_wait().map_err(|e| e.to_string())? {
            return Ok(status.code());
        }
        thread::sleep(Duration::from_millis(15));
    }
}

pub fn run(command: &mut Command, stop: &AtomicBool) -> Result<Output, String> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = spawn(command)?;
    let stdout = read_all(child.0.stdout.take().expect("stdout is piped"));
    let stderr = read_all(child.0.stderr.take().expect("stderr is piped"));
    let code = wait(&mut child, stop)?;
    Ok(Output { code, stdout: stdout.join().unwrap_or_default(), stderr: stderr.join().unwrap_or_default() })
}

/// Sends `input` through `first | second`. Returns the output of both programs.
pub fn pipe(
    input: String,
    first: &mut Command,
    second: &mut Command,
    stop: &AtomicBool,
) -> Result<(Output, Output), String> {
    first.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut a = spawn(first)?;
    let mut stdin = a.0.stdin.take().expect("stdin is piped");
    thread::spawn(move || stdin.write_all(input.as_bytes()));
    let a_err = read_all(a.0.stderr.take().expect("stderr is piped"));

    second.stdin(Stdio::from(a.0.stdout.take().expect("stdout is piped")));
    second.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut b = spawn(second)?;
    let b_out = read_all(b.0.stdout.take().expect("stdout is piped"));
    let b_err = read_all(b.0.stderr.take().expect("stderr is piped"));

    let b_code = wait(&mut b, stop)?;
    let a_code = wait(&mut a, stop)?;
    Ok((
        Output { code: a_code, stdout: String::new(), stderr: a_err.join().unwrap_or_default() },
        Output { code: b_code, stdout: b_out.join().unwrap_or_default(), stderr: b_err.join().unwrap_or_default() },
    ))
}

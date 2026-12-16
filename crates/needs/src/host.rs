//! What `check` asks of the machine, behind a trait so the tests can stand in a fake one.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use needs_core::py;

/// The machine `check` looks at.
pub trait Host {
    /// linux, macos or windows.
    fn os(&self) -> &str;
    /// Whether a command is on PATH (`shutil.which`).
    fn which(&self, name: &str) -> bool;
    /// An environment variable that is set and not empty.
    fn env(&self, name: &str) -> Option<String>;
    /// stdout then stderr of a command that exits 0 within the timeout; `None` otherwise.
    fn run(&self, argv: &[&str], timeout: Duration) -> Option<String>;
    /// Whether `/dev/dri` has a `renderD*` node; `None` when `/dev/dri` is not a folder.
    fn render_node(&self) -> Option<bool>;
    /// Whether a HEAD request to the URL answers below 400 within 5 s.
    fn head(&self, url: &str) -> bool;
}

/// This machine.
#[derive(Debug, Default, Clone, Copy)]
pub struct RealHost;

impl Host for RealHost {
    fn os(&self) -> &str {
        if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(windows) {
            "windows"
        } else {
            "linux"
        }
    }

    fn which(&self, name: &str) -> bool {
        which::which(name).is_ok()
    }

    fn env(&self, name: &str) -> Option<String> {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string_lossy().into_owned())
    }

    fn run(&self, argv: &[&str], timeout: Duration) -> Option<String> {
        run_with_timeout(argv, timeout)
    }

    fn render_node(&self) -> Option<bool> {
        let dri = Path::new("/dev/dri");
        if !dri.is_dir() {
            return None;
        }
        let entries = std::fs::read_dir(dri).ok()?;
        Some(
            entries
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().starts_with("renderD")),
        )
    }

    fn head(&self, url: &str) -> bool {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        agent.head(url).call().is_ok()
    }
}

/// Run a command with captured output; kill it at the timeout (Python's `subprocess.run(..., timeout=)`).
fn run_with_timeout(argv: &[&str], timeout: Duration) -> Option<String> {
    let (program, rest) = argv.split_first()?;
    // omma:ignore rust-command-dynamic the program is a tool name from the user's own needs.yaml, run with no shell
    let mut child = Command::new(program)
        .args(rest)
        // A probe must not install: rustup and its proxies would fetch a pinned toolchain, and the kill at the
        // timeout then leaves it half-written.
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take().map(drain);
    let stderr = child.stderr.take().map(drain);
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) | Err(_) => {
                // A child that already exited cannot be killed; either way it is reaped below.
                drop(child.kill());
                drop(child.wait());
                break None;
            }
        }
    };
    let out = stdout
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    let err = stderr
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    if !status?.success() {
        return None;
    }
    // Python's text mode: decode, then universal newlines.
    let text = |bytes: &[u8]| py::universal_newlines(&String::from_utf8_lossy(bytes));
    Some(format!("{}{}", text(&out), text(&err)))
}

/// Read a pipe to its end on a thread (a read error keeps what was read, as a killed child's pipe does).
fn drain(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut buffer = Vec::new();
        drop(pipe.read_to_end(&mut buffer));
        buffer
    })
}

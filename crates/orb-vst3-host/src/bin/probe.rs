//! The safe scan's probe: the disposable child process that introspects a
//! `.vst3` outside the app process.
//!
//! It is the same name and protocol as `vst3-host` 0.11.2's
//! `vst3-host-probe`, and the same introspection
//! (`vst3_host::get_detailed_plugin_info`): argv[1] is the plugin's path,
//! the result comes out as one line of JSON on stdout and any failure exits
//! with a non-zero code. `vst3-host`'s `discover_plugins_safe` looks for
//! this binary next to the executable (or in `target/{debug,release}`
//! under cargo) or in `VST3_HOST_PROBE_PATH`.
//!
//! A plugin that aborts on startup kills this process, not the app: the
//! parent sees the death by signal and skips the plugin instead of dying
//! with it.
//!
//! Stdout diversion (the difference from the `vst3-host` probe): the parent
//! reads only the FIRST line of stdout expecting the JSON, and some plugins
//! are chatty — Dexed prints an ASCII banner on stdout when loading — which
//! breaks the protocol two ways: the first line read is the banner, not the
//! JSON, and when the parent drops the pipe the JSON's `println!` blows up
//! with EPIPE (`println!` panics when the write fails; exit 101). So, on
//! Unix, the probe saves stdout, diverts fd 1 to `/dev/null` during the
//! introspection (the plugin's banner goes to the trash) and writes the
//! JSON to the saved fd. Without the diversion, `vst3-host` 0.11.2's
//! `discover_plugins_safe` fails on any plugin that writes to stdout when
//! loading — proven in the spike with Dexed (see `tests/spike.rs`).

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// Where the JSON comes out: the saved stdout (Unix, with the diversion)
/// or the normal stdout.
enum JsonOut {
    #[cfg(unix)]
    Saved(std::fs::File),
    Stdout(std::io::Stdout),
}

impl Write for JsonOut {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            JsonOut::Saved(f) => f.write(buf),
            JsonOut::Stdout(f) => f.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(unix)]
            JsonOut::Saved(f) => f.flush(),
            JsonOut::Stdout(f) => f.flush(),
        }
    }
}

/// On Unix, saves stdout and diverts fd 1 to `/dev/null` until the process
/// ends. Returns the saved stdout's file, where the JSON comes out.
/// Off Unix there is no diversion (Windows needs `SetStdHandle`; Phase 1).
#[cfg(unix)]
fn silence_plugin_stdout() -> Option<std::fs::File> {
    use std::os::unix::io::FromRawFd;
    unsafe {
        let saved = libc::dup(1);
        if saved < 0 {
            return None;
        }
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY);
        if null < 0 {
            libc::close(saved);
            return None;
        }
        if libc::dup2(null, 1) < 0 {
            libc::close(null);
            libc::close(saved);
            return None;
        }
        libc::close(null);
        Some(std::fs::File::from_raw_fd(saved))
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: vst3-host-probe <path-to-plugin.vst3>");
        return ExitCode::from(2);
    };
    let path = PathBuf::from(path);

    // The diversion is installed BEFORE loading the plugin: the banner
    // (and any other plugin write to stdout) goes to /dev/null.
    #[cfg(unix)]
    let mut out = match silence_plugin_stdout() {
        Some(f) => JsonOut::Saved(f),
        None => JsonOut::Stdout(std::io::stdout()),
    };
    #[cfg(not(unix))]
    let mut out = JsonOut::Stdout(std::io::stdout());

    match vst3_host::get_detailed_plugin_info(&path) {
        Ok(info) => match serde_json::to_string(&info) {
            // `writeln!`, not `println!`: a failed write is an exit code,
            // never a panic (`println!` panics on EPIPE and the parent
            // records it as a plugin crash).
            Ok(json) => match writeln!(out, "{json}").and_then(|_| out.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("failed to write plugin info: {e}");
                    ExitCode::from(3)
                }
            },
            Err(e) => {
                eprintln!("failed to serialize plugin info: {e}");
                ExitCode::from(3)
            }
        },
        Err(e) => {
            eprintln!("failed to introspect {}: {e}", path.display());
            ExitCode::FAILURE
        }
    }
}

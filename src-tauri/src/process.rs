//! Shared process spawning helpers.
//!
//! Every external tool (ffmpeg, ffprobe, streamlink) is a console program.
//! Launching one from a GUI-only process on Windows otherwise allocates a
//! visible console window, so all spawns go through [`command`].

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

/// Win32 `CREATE_NO_WINDOW`. Ignored on other platforms.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Flags applied to every child process so background tools stay invisible.
pub fn no_window_flags() -> u32 {
    #[cfg(windows)]
    {
        CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// ffmpeg and ffprobe reject `--version`; streamlink rejects `-version`.
pub fn version_args(program: impl AsRef<OsStr>) -> &'static [&'static str] {
    let name = Path::new(program.as_ref())
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    match name.as_str() {
        "ffmpeg" | "ffprobe" => &["-version"],
        _ => &["--version"],
    }
}

/// Build a child process that never flashes a console window on Windows.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(no_window_flags());
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffmpeg_tools_probe_with_single_dash_version() {
        assert_eq!(version_args("ffmpeg"), &["-version"]);
        assert_eq!(version_args("ffprobe"), &["-version"]);
    }

    #[test]
    fn other_tools_probe_with_double_dash_version() {
        assert_eq!(version_args("streamlink"), &["--version"]);
        assert_eq!(version_args("C:\\tools\\custom-link.exe"), &["--version"]);
    }

    #[test]
    fn windows_commands_request_hidden_console() {
        let flags = no_window_flags();
        if cfg!(windows) {
            assert_eq!(flags, 0x0800_0000);
        } else {
            assert_eq!(flags, 0);
        }
    }
}

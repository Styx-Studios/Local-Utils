//! Starting with the system, through `craft-tray`: a value under `HKCU\...\Run` on Windows, an XDG
//! autostart entry (`~/.config/autostart/local-utils.desktop`) on Linux.
//!
//! Per user on purpose: starting at sign-in needs no elevation, and the MSI is per-machine (the
//! installer cannot write to anyone's profile). The system is the source of truth (`enabled` always
//! reads it again); `autostart_ok` in the config is only a cache so the UI opens consistent.

use craft_tray::autostart::Entry;

/// The names are stable: they are how the app finds its entry (and removes it) later.
pub const ENTRY: Entry = Entry { run_value: "LocalUtils", desktop_file: "local-utils.desktop", name: "Local Utils", icon: "local-utils", args: &[] };

/// Is the app set to start at sign-in?
pub fn enabled() -> bool {
    ENTRY.enabled()
}

/// Turns the autostart on or off. Off is idempotent (a missing entry is fine). The error says what
/// was being done and to what (the Run value, the autostart file), for the status line.
pub fn set(on: bool) -> Result<(), String> {
    ENTRY.set(on).map_err(|e| describe(on, &e))
}

fn describe(on: bool, e: &std::io::Error) -> String {
    format!("{} ({e})", if on { "turning it on" } else { "turning it off" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_says_what_was_being_done() {
        let e = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "write the Run value \"LocalUtils\": Access is denied.");
        assert_eq!(describe(true, &e), "turning it on (write the Run value \"LocalUtils\": Access is denied.)");
        assert!(describe(false, &e).starts_with("turning it off ("));
    }

    /// The Linux entry must point at the launcher's own names, or the desktop shows a blank icon.
    #[test]
    fn the_linux_entry_uses_the_packaged_names() {
        let desktop = include_str!("../packaging/linux/local-utils.desktop");
        assert!(desktop.lines().any(|l| l == format!("Icon={}", ENTRY.icon)), "Icon= of the packaged launcher");
        assert_eq!(ENTRY.desktop_file, "local-utils.desktop");
        assert!(ENTRY.args.is_empty(), "the app starts the same way at sign-in");
    }
}

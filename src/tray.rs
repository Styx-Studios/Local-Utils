//! The tray (Windows): the icon with its "Open"/"Quit" menu, through `craft-tray`, and the thread
//! that serves its commands.
//!
//! The thread is needed: with the window hidden eframe freezes (no WM_PAINT, no frame), so the
//! tray's commands cannot depend on the UI loop. They show the window through `winctl` (the system,
//! directly) and only tell the app over the channel, which is drained at the start of each frame.
//!
//! Off Windows there is no tray: the app lives in it by hiding its window, and a Wayland window
//! cannot be hidden and shown again. The channel is born disconnected and the X closes the app.

/// A command from the tray (its own thread → the app).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
// Off Windows `spawn` is a stub and nothing builds the variants.
#[cfg_attr(not(windows), allow(dead_code))]
pub enum TrayCmd {
    /// Show and focus the window (a click on the icon, or "Open").
    Show,
    /// Quit FOR REAL: the app saves the history and ends the process.
    Quit,
}

/// The words of the menu and the icon. Built once at start, in the language of the boot (changing
/// the language applies at the next start, like everything that belongs to the system).
// Off Windows there is no menu (`spawn` ignores the labels).
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Labels {
    pub tooltip: String,
    pub open: String,
    pub quit: String,
}

/// The tray glyph (from the studio's `tray-icons`): dark on a light taskbar, white on a dark one.
#[cfg(windows)]
const ART: craft_tray::Art = craft_tray::art!("../icons/tray");

#[cfg(windows)]
mod imp {
    use std::sync::mpsc::{Receiver, channel};

    use super::{ART, Labels, TrayCmd};
    use crate::winctl;

    pub use craft_tray::Tray;

    /// Puts the icon in the tray and starts the thread that serves its commands. Returns the tray
    /// (the app keeps it alive; its drop removes the icon) and the channel the frame drains.
    pub fn spawn(labels: Labels) -> (Option<Tray>, Receiver<TrayCmd>) {
        let (app_tx, app_rx) = channel::<TrayCmd>();
        let (cmd_tx, cmd_rx) = channel::<TrayCmd>();

        // A tray that does not come up does not take the app down (the X then closes for real).
        let tray = craft_tray::spawn(
            craft_tray::Spec {
                id: "local-utils",
                tooltip: labels.tooltip,
                art: ART,
                // A left click on the icon opens (it does not toggle).
                click: Some(TrayCmd::Show),
                menu: vec![craft_tray::Item::new(labels.open, TrayCmd::Show), craft_tray::Item::new(labels.quit, TrayCmd::Quit)],
            },
            cmd_tx,
        );

        let handle = std::thread::Builder::new().name("utils-tray".into()).spawn(move || {
            // A hidden window runs no frame: showing happens here, on the system directly, and the
            // event only tells the app (which asks for a repaint or ends the process). This thread
            // also consumes the "show yourself" flag of a second instance (single-instance, see
            // main): the frame does not run with the window hidden, so it cannot be the app.
            let show_flag = crate::prefs::config_dir(crate::app::APP_ID).join("show.flag");
            loop {
                match cmd_rx.recv_timeout(std::time::Duration::from_millis(200)) {
                    Ok(cmd) => match cmd {
                        TrayCmd::Show => {
                            winctl::show();
                            let _ = app_tx.send(TrayCmd::Show);
                        }
                        TrayCmd::Quit => {
                            // The window visible first: "Quit" runs in the frame (which only
                            // exists with the window awake), saves and ends.
                            winctl::show();
                            let _ = app_tx.send(TrayCmd::Quit);
                        }
                    },
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        if std::fs::remove_file(&show_flag).is_ok() {
                            winctl::show();
                            let _ = app_tx.send(TrayCmd::Show);
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        if let Err(e) = handle {
            eprintln!("tray: thread: {e}");
        }

        (tray, app_rx)
    }
}

#[cfg(not(windows))]
mod imp {
    use std::sync::mpsc::{Receiver, channel};

    use super::{Labels, TrayCmd};

    /// Off Windows there is no tray: an empty type so the signature matches.
    #[allow(dead_code)] // never built on this target; it exists for the type of `spawn`.
    pub struct Tray;

    pub fn spawn(_labels: Labels) -> (Option<Tray>, Receiver<TrayCmd>) {
        let (_tx, rx) = channel();
        (None, rx)
    }
}

// Off Windows `Tray` does not exist (stub): only `spawn` is re-exported.
#[cfg(not(windows))]
pub use imp::spawn;
#[cfg(windows)]
pub use imp::{Tray, spawn};

// The glyph is only built where there is a tray.
#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_tray_glyph_has_every_size_and_contrasts_with_the_taskbar() {
        assert_eq!(super::ART.check(), Ok(()));
    }
}

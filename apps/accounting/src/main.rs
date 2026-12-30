//! accounting — one window, one folder, no network.
//!
//! The binary does three things the libraries deliberately do not: it reads the clock,
//! it opens the vault the machine resolves, and it hands both to the interface. A
//! refusal — the folder is inside a repository, another window holds it — is shown in
//! the window rather than written to a console nobody sees, because this build has no
//! console.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![allow(unreachable_pub)]
// A release build is a window, not a terminal: without this Windows attaches a
// console that flashes behind the window on every launch.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clock;

use accounting_ui::app::{Failure, WINDOW_MIN, WINDOW_START};
use accounting_ui::{App, Session, brand};

use std::ffi::OsString;
use std::path::PathBuf;

/// The icon is square and this many pixels on a side.
///
/// The bytes are the application tile from `assets/logo/`, and they are the same bytes
/// the header paints: one constant, so the title bar and the window cannot disagree.
/// The tile's ink fill is what keeps a white crystal readable on a light title bar as
/// well as a dark one, and it costs the application no image decoder
/// (`assets/logo/BRAND.md`).
const ICON_SIZE: u32 = 64;

/// The folder given with `--vault <path>` or `--vault=<path>`.
///
/// The window has no command line of its own, so this is the smallest door that lets a
/// person who cannot write to the default folder choose one they can.
fn vault_argument(arguments: impl Iterator<Item = OsString>) -> Option<PathBuf> {
    let mut arguments = arguments;
    while let Some(argument) = arguments.next() {
        if argument == "--vault" {
            return arguments.next().map(PathBuf::from);
        }
        if let Some(text) = argument.to_str()
            && let Some(value) = text.strip_prefix("--vault=")
            && !value.is_empty()
        {
            return Some(PathBuf::from(value));
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    let today = clock::today_in_lisbon();
    let year = today.get(..4).and_then(|year| year.parse().ok()).unwrap_or(2026);
    let version = env!("CARGO_PKG_VERSION").to_owned();
    let vault = vault_argument(std::env::args_os().skip(1));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("accounting {version}"))
            .with_app_id("accounting")
            .with_inner_size(WINDOW_START)
            // Both sizes live in the interface crate: the smallest allowed height is
            // what keeps the rail's ten pages and the profile on screen, so the number
            // belongs beside the rail rather than beside the window's title bar.
            .with_min_inner_size(WINDOW_MIN)
            .with_icon(egui::IconData {
                rgba: brand::TILE.to_vec(),
                width: ICON_SIZE,
                height: ICON_SIZE,
            }),
        ..Default::default()
    };

    eframe::run_native(
        "accounting",
        options,
        Box::new(move |cc| match Session::open(vault.as_deref(), &version, year) {
            Ok(session) => Ok(Box::new(App::new(cc, session, &today, year))),
            Err(error) => Ok(Box::new(Failure::new(cc, error.to_string(), &today))),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::vault_argument;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn a_vault_path_may_be_a_separate_argument_or_attached_with_an_equals_sign() {
        let separate = ["--vault", r"C:\tmp\vault"].map(OsString::from);
        assert_eq!(
            vault_argument(separate.into_iter()),
            Some(PathBuf::from(r"C:\tmp\vault"))
        );
        let attached = ["--vault=C:/tmp/vault"].map(OsString::from);
        assert_eq!(
            vault_argument(attached.into_iter()),
            Some(PathBuf::from("C:/tmp/vault"))
        );
        let none = ["--something-else"].map(OsString::from);
        assert_eq!(vault_argument(none.into_iter()), None);
    }
}

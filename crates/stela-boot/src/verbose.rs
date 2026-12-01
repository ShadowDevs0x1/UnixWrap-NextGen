//! The screen of a boot in the style of macOS's verbose mode (`-v`).
//!
//! Until macOS prints anything, the screen shows Stela's own steps as plain
//! white text on black: no Stambha header, no `[  ok  ]` marks, no moving
//! marker. The moment macOS's console prints its first line, Stela's text
//! is cleared and macOS's console runs full screen, line after line, with a
//! block cursor about [`CURSOR_PIXELS`] wide at the end of the text, on the
//! last, empty line. The same goes for the installer's console. Stela's
//! text comes back only for a failure, which it adds under macOS's text.
//!
//! The guest's console reaches Stela a whole line at a time (a line is
//! handed over when its line break arrives, or after 1024 bytes), so the
//! cursor moves down with each line, and sits at the end of a long line's
//! first part until the rest comes; it does not follow single letters.
//!
//! The text is [`crate::console`]'s grid in its 8x16 monospaced bitmap font
//! (Spleen, `console/font.rs`), drawn at the screen's whole-pixel scale. The
//! picker's page is not changed: this applies from the moment an entry is
//! chosen. `\EFI\stela\canopy.cfg`, which also names the picker's theme,
//! may hold one more line:
//!
//! ```text
//! verbose=1      the default: Stela's steps until macOS prints, then
//!                macOS's console full screen
//! verbose=stela  Stela's steps always, with macOS's lines under the
//!                running step, as in a boot without the takeover
//! verbose=0      Stambha's own screen, as before
//! verbose=all    (diagnostics builds only) every line the log gets goes
//!                to the screen, and nothing else is drawn
//! ```
#[cfg(feature = "diagnostics")]
use crate::output;
use alloc::{format, string::String};
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use uefi::{
    CString16,
    fs::{FileSystem, PathBuf},
};

const CONFIG: &str = "\\EFI\\stela\\canopy.cfg";

/// macOS's verbose console: white on black.
pub const BACKGROUND: u32 = 0x00_0000;
pub const TEXT: u32 = 0xff_ffff;

/// The most columns of text: a verbose boot uses the screen's whole width.
pub const COLUMNS: usize = 400;

/// The most of macOS's console lines kept to show under the running step
/// when macOS does not take the screen: a screen of them.
pub const STREAM_LINES: usize = 400;

/// How wide the block cursor is, in screen pixels, rounded to whole cells.
pub const CURSOR_PIXELS: usize = 25;

const OFF: u8 = 0;
const STELA: u8 = 1;
const MACOS: u8 = 2;
const ALL: u8 = 3;

static MODE: AtomicU8 = AtomicU8::new(MACOS);

/// Whether macOS's console has taken the screen.
static MACOS_SHOWN: AtomicBool = AtomicBool::new(false);

/// Whether the screen is in the verbose style.
pub fn on() -> bool {
    MODE.load(Ordering::Relaxed) != OFF
}

/// Whether the screen shows every line the log gets, and nothing else.
pub fn all() -> bool {
    MODE.load(Ordering::Relaxed) == ALL
}

/// Whether macOS's console has the screen: Stela draws only a failure.
pub fn guest_running() -> bool {
    MACOS_SHOWN.load(Ordering::Relaxed)
}

/// The colour behind the text.
pub fn background() -> u32 {
    if on() {
        BACKGROUND
    } else {
        crate::ui::BACKGROUND
    }
}

/// A finished step's line: its text, with a word before a warning or a
/// failure, which have no coloured mark here.
pub fn finished(mark: char, text: &str) -> String {
    match mark {
        'w' => format!("warning: {text}"),
        'f' => format!("FAILED: {text}"),
        _ => String::from(text),
    }
}

/// A line macOS's console printed (`complete` once its line break came):
/// the first one clears Stela's text and starts macOS's full screen.
pub fn guest(text: &str, complete: bool) {
    if MODE.load(Ordering::Relaxed) != MACOS {
        return;
    }
    if !MACOS_SHOWN.load(Ordering::Relaxed) {
        // Not taken (the console is busy or kept): try with the next line.
        if !crate::console::fresh() {
            return;
        }
        MACOS_SHOWN.store(true, Ordering::Relaxed);
    }
    crate::console::guest_text(text, complete);
}

/// Draw the lines [`guest`] took since the last call.
pub fn flush() {
    if guest_running() {
        crate::status::guest_present();
    }
}

fn mode_of(text: &str) -> u8 {
    for line in text.lines() {
        if let Some(value) = line.trim().strip_prefix("verbose=") {
            return match value.trim().to_ascii_lowercase().as_str() {
                "0" | "off" | "no" | "false" => OFF,
                "stela" | "steps" => STELA,
                "all" if cfg!(feature = "diagnostics") => ALL,
                _ => MACOS,
            };
        }
    }
    MACOS
}

/// Read `verbose=` from `canopy.cfg` on `volume`, before the console takes
/// the screen. Without the file or the line, macOS's console takes the
/// screen when it prints.
pub fn configure(volume: &mut FileSystem) {
    let text = CString16::try_from(CONFIG)
        .map(PathBuf::from)
        .ok()
        .and_then(|path| volume.read(&path).ok())
        .and_then(|data| String::from_utf8(data).ok());
    let mode = text.as_deref().map_or(MACOS, mode_of);
    MODE.store(mode, Ordering::Relaxed);
    // `output::raw_screen` is only in a diagnostics build.
    #[cfg(feature = "diagnostics")]
    {
        if mode == ALL {
            output::raw_screen();
        }
    }
}

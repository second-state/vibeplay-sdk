//! The VibePlay library to write games and small apps. Each one is a full-screen app on QingOS: 240×160, 256 colors, 60 frames a second.
//!
//! ```ignore
//! use vibeplay::full::{Frame, Keys};
//! use std::sync::Mutex;
//! static G: Mutex<Option<(Frame, Keys)>> = Mutex::new(None);
//! vibeplay::main!(|app| {
//!     app.every(|| {
//!         let mut g = G.lock().unwrap();
//!         let (f, k) = g.get_or_insert_with(Default::default);
//!         k.read();
//!         f.clear(0);
//!         f.show();
//!     });
//! });
//! ```
//!
//! - [`full`]: the screen (`Frame`), keys (`Keys`), tones (`tone`), sprites, tile maps, camera, music.
//! - [`FONT`]: the built-in bitmap font, with English and Chinese.
//! - [`save`], [`load`]: saves. They stay on the handheld, in a place for this game only.
//! - [`now`]: the local time now, for apps such as clocks and pets.
//! - [`main!`]: the entry point of the game. It calls the function that you give to `app.every` once each frame.

pub use qapp::full;
pub use qapp::main;

mod font;
mod time;
pub use time::{now, Time};
/// The built-in bitmap font: 12 pixels high, with ASCII and all characters of GB2312 (Fusion Pixel Font, OFL-1.1). `frame.text(&FONT, x, y, "text", color)`.
pub use font::FONT;

/// Write a save. `name` is a file name (no slash, and it does not start with `.`).
pub fn save(name: &str, bytes: &[u8]) -> bool {
    qapp::host::data_write(name, bytes).is_ok()
}

/// Read a save. Returns None if there is none.
pub fn load(name: &str) -> Option<Vec<u8>> {
    qapp::host::data_read(name)
}

/// Delete a save.
pub fn erase(name: &str) -> bool {
    qapp::host::data_delete(name).is_ok()
}

/// Write a line to the log. `vibeplay run` prints it in the terminal. On the handheld, it goes to the system log.
pub fn log(s: &str) {
    qapp::host::log(s)
}

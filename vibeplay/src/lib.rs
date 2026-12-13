//! VibePlay 写游戏和小 app 的库。它们都是 QingOS 上的一个整屏 app：240×160、256 色、每秒 60 帧。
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
//! - [`full`]：画面（`Frame`）、按键（`Keys`）、音调（`tone`）、精灵、地图块、镜头、音乐。
//! - [`FONT`]：自带的点阵字，中文英文都有。
//! - [`save`]、[`load`]、[`list`]：存档。存在掌机上这个游戏自己的地方。
//! - [`asset`]：读跟着游戏装来的文件（游戏目录 `assets/` 下的）。
//! - [`now`]：现在的本地时间，时钟、宠物这种 app 用。
//! - [`main!`]：游戏的入口。每帧调一次你交给 `app.every` 的函数。

pub use qapp::full;
pub use qapp::main;

mod font;
mod time;
pub use time::{now, Time};
/// 自带的点阵字：12 像素高，ASCII 和 GB2312 的全部字（缝合像素字体，OFL-1.1）。`frame.text(&FONT, x, y, "字", 颜色)`。
pub use font::FONT;

/// 存一份档。`name` 是一个文件名（没有斜杠，不以 `.` 开头）。
pub fn save(name: &str, bytes: &[u8]) -> bool {
    qapp::host::data_write(name, bytes).is_ok()
}

/// 读一份档。没有回 None。
pub fn load(name: &str) -> Option<Vec<u8>> {
    qapp::host::data_read(name)
}

/// 删一份档。
pub fn erase(name: &str) -> bool {
    qapp::host::data_delete(name).is_ok()
}

/// 存着的所有档的名字，排好序。没有就是空的。
pub fn list() -> Vec<String> {
    qapp::host::data_list()
}

/// 读一个跟着游戏装来的文件：游戏目录 `assets/` 下的，只读。`name` 是文件名，比如 `levels.txt`
/// （不带 `assets/`，没有子目录）。没有回 None。
///
/// 关卡、对话这种数据放这里，不用写进代码。改了要重新打包。
pub fn asset(name: &str) -> Option<Vec<u8>> {
    qapp::host::asset_read(name)
}

/// 记一行日志：`vibeplay run` 印在终端里，掌机上进系统日志。
pub fn log(s: &str) {
    qapp::host::log(s)
}

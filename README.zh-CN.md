# VibePlay SDK

[English](README.md) · 中文

做 [VibePlay](https://vibeplay.korekore.ai/) 掌机上的像素游戏和小 app：240×160、256 色、每秒 60 帧，四个声道的芯片音。
用 Rust 写，编成 wasm。你自己写，或者让 agent 写：Claude Code、Codex 都行，别的 agent 也行。

掌机介绍、[开发文档](https://vibeplay.korekore.ai/docs)和[游戏集市](https://vibeplay.korekore.ai/market)都在网站上（网站有英文和日文）。

要先有 Rust。没有就先到 [rustup.rs](https://rustup.rs) 装。
下面第一条装现成的程序，macOS 和 Linux 能用（x86_64、arm64）。Windows 要自己编：`cargo install` 的命令在[最新的 Release](https://github.com/second-state/vibeplay-sdk/releases/latest) 说明里。
下面这几条在你自己的终端里跑，在打开 agent 之前。别让 agent 跑 `vibeplay skill install`：它要往 `~/.claude/skills` 里写，Claude Code 不让 agent 改它自己的配置，会拦下。
命令行的字跟着系统语言：系统是中文说中文，别的说英文。设 `VIBEPLAY_LANG=zh` 或 `en` 可以指定。
命令跑完，有新版会提示一句（一天最多查一次）。跑 `vibeplay update` 升级，再跑一次 `vibeplay skill install`。设 `VIBEPLAY_NO_UPDATE_CHECK=1` 不查。

```sh
curl -fsSL https://github.com/second-state/vibeplay-sdk/releases/latest/download/install.sh | sh
rustup target add wasm32-unknown-unknown
vibeplay doctor               # 查缺什么，给出补上的命令
vibeplay skill install        # 给 Claude Code、Codex 装上说明；别的 agent 让它跑 vibeplay skill

vibeplay new star-catch && cd star-catch
vibeplay run                  # 开窗口玩
vibeplay web                  # dist/star-catch.html：一个文件，浏览器里就能玩，能发给别人
vibeplay pack                 # dist/star-catch.vp：拷进 TF 卡的 games 或「游戏」目录
vibeplay pair 192.168.1.23    # 和掌机配对（设置 → 系统里打开控制台）
vibeplay push --watch         # 推到掌机上直接开，一改就再推
```

## 里面有什么

| 目录 | 是什么 |
|---|---|
| `vibeplay/` | 写游戏的库：画面、按键、声音、精灵、地图、镜头、音乐、存档，自带中英文点阵字 |
| `cli/` | `vibeplay` 命令行：起游戏、开窗口玩、按脚本跑、截图、出网页版、打包、推到掌机 |
| `web/` | 网页版的播放器：`vibeplay web` 把它和游戏塞进一个 HTML |
| `skill/SKILL.md` | 给 agent 的说明。`vibeplay skill` 印出来 |
| `templates/blank/` | `vibeplay new` 起的模板：《捡星星》 |
| `examples/` | 四款做完的游戏、五个小 app，抄着做 |
| `tools/` | 生成自带字体（`make-font.py`）、画样板的封面（`game-covers.py`、`covers/`） |

## 四款样板

- `courier`《疾风邮差》：横版跳跃，六关。
- `thunder`《雷霆突击》：横版射击，四关，两个突击队员选一个。
- `skyfire`《烈空战机》：竖版飞机射击，四关，每关最后一个大怪。
- `ironcamp`《铁壳守营》：俯视的坦克战，二十关。

## 五个小 app 样板

不只是游戏。这几个只要几个按键，不联网：

- `mathstar`《口算星星》：给孩子的口算。十道题，三选一，答对一道给一颗星。
- `pixelpup`《像素小狗》：随真的时间会饿的像素小狗。A 喂饭，B 遛狗，夜里睡觉。
- `deskclock`《桌面时钟》：放在键盘边上的大像素时钟，下面是个鱼缸。
- `scorepad`《记分板》：2 到 6 个人的记分板，能撤销，能掷骰子。
- `beatbox`《节拍盒》：八步的节拍器，四行，能调速度。

`vibeplay run examples/courier` 开窗口玩，`vibeplay web examples/courier` 出网页版。

网页版放进自己的网页：`<iframe src="courier.html?embed">`，只剩画面。外面的网页用 `postMessage({ vgKey: "a", down: true })` 按键，`down: false` 松开。

## 中文和英文

掌机的系统有英文和中文两种，默认英文，人在设置里换。游戏用 `vibeplay::full::lang()` 问现在是哪种，出字时二选一：

```rust
use vibeplay::full::lang;
frame.text_center(&FONT, 70, lang().pick("PRESS START", "按 START 开始"), WHITE);
```

每次出字都问一次，别存起来：人在菜单层里换了语言，回到游戏马上就变。
清单里 `title` 写英文名，`title_zh` 写中文名，掌机的家上按系统的语言显示。
开发机上 `vibeplay run`、`shot` 加 `--lang zh` 看中文。网页版地址加 `?lang=zh`，没写就看浏览器的语言，页面下面也能换；嵌着它的网页用 `postMessage({ vgLang: "zh" })` 换。

游戏不一定两种都要。只用一种语言的游戏，字直接写那一种，不用 `lang()`；名字写在 `title`，不写 `title_zh`。
Skill 会在 agent 动手之前先问你要哪几种语言。

## agent 怎么自己验

agent 看不到窗口，所以命令行能不开窗口跑：

```sh
vibeplay shot --frames 60,300 --input s.txt     # 跑到第 60、300 帧各存一张 PNG，agent 读图看
vibeplay run --headless --frames 300 --input s.txt   # 印出每一个音调
```

按键脚本一行一条：`0-29 right` 是前 30 帧按着右，`30 a` 是第 30 帧按 A。
画面、声音、按键的代码和掌机上的是同一份，开发机上看到什么，掌机上就是什么。

## 装到掌机上

- **Wi‑Fi**：掌机上进设置 → 系统，打开控制台，屏上有地址和 6 位口令。
  `vibeplay pair <地址>` 输口令。掌机出厂时控制台关着。口令每次开机都换，重启后再配一次。
  每推一次，掌机屏上都问。按 A 装，按 B 不装。
  用 `--watch` 时再打开开发者模式（设置 → 系统，重启生效）：这时只在新游戏、或者要换掉集市装的游戏时问，一改就直接换上。
  开发者模式也把调试工具开给局域网，用完关掉。
  以后 `vibeplay push` 打包、推过去、直接打开。同一个游戏再推直接换，存档留着。新游戏掌机上问一次，要人按 A。
- **TF 卡**：`vibeplay pack` 出的 `.vp` 拷进卡上的 `games` 目录（叫「游戏」也行）。插上掌机开机就安装。
- **集市**：`vibeplay login` 登录一次（在浏览器里登 GitHub）。以后 `vibeplay publish` 查游戏、不开窗口跑 600 帧、截三张图、上传，马上上架，别人的掌机就能装。
  每发一次 `version` 要往上加。`vibeplay status` 看你的游戏，`vibeplay unpublish <名字>` 下架。
  想同时公开源码，加 `--source`。只传 `Cargo.toml`、`Cargo.lock`、`app.toml`、`src/`、`assets/`（压缩后最多 2 MB），传之前先列出来。每个游戏第一次要你输 yes。开源协议默认 MIT，要别的在 `app.toml` 里写 `license`。
- **改一改**：集市上公开了源码的游戏，`vibeplay remix <名字> [新目录]` 下载它的源码，起一个你的新游戏，记下改自哪一版。改完照常 `publish`，集市上会写「改自」原来那个游戏。
- **掌机连 Wi-Fi**：在设置里用十字键输口令。

`.vp` 是一个 tar.gz：`app.toml`、`bin/<名字>.wasm`、给掌机编好的 `bin/<名字>.cwasm`、`assets/`。
推送和 TF 卡的包，`pack` 还在开发机上编好 `.cwasm`。掌机不用包里的 `.cwasm`，掌机从 `.wasm` 自己编，所以旧包不用重新打。
集市的包不带 `.cwasm`，掌机从 `.wasm` 自己编。

## 建在什么上

游戏是 [QingOS](https://qingos.korekore.ai/zh/) 上的一个整屏 app。写 app 的库（qapp）和放整屏 app 的库（qfull）在 [qingos-sdk](https://github.com/second-state/qingos-sdk) 里，这里用 git 依赖。

`Cargo.toml` 把 qingos-sdk 钉在一个提交上，所以用同一个 SDK 版本的游戏，每次拿到的代码都一样。QingOS 换了 qingos-sdk 的提交，这里也要改 `rev`（发版步骤在 [AGENTS.md](AGENTS.md)）。掌机只认同一个 wasmtime 主版本编的 `.cwasm`；认不了就从 `.wasm` 重编一次。

## 开源协议

MIT。自带的点阵字是缝合像素字体（OFL-1.1），全文在 `vibeplay/fonts/fusion-pixel-font/`。

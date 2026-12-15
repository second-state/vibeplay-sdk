# VibePlay SDK

English · [中文](README.zh-CN.md)

Make pixel games and small apps for the [VibePlay](https://vibeplay.korekore.ai/) handheld: 240×160, 256 colors, 60 frames a second, four chip-sound channels.
You write games in Rust and build them to wasm. Write them yourself, or let an agent write them. Claude Code and Codex work, and so do other agents.

See the website for more about the handheld, the [developer docs](https://vibeplay.korekore.ai/docs) and the [game market](https://vibeplay.korekore.ai/market).

You need Rust. If you do not have it, install it from [rustup.rs](https://rustup.rs) first.
The first command below installs a ready program for macOS or Linux (x86_64 and arm64). On Windows, build it: the `cargo install` command is in the notes of the [latest release](https://github.com/second-state/vibeplay-sdk/releases/latest).
Run these commands in your own terminal, before you open the agent. Do not ask the agent to run `vibeplay skill install`: it writes to `~/.claude/skills`, and Claude Code does not let an agent change its own configuration, so it stops the command.
The command line uses the system language: Chinese on a Chinese system, English on all others. Set `VIBEPLAY_LANG=zh` or `VIBEPLAY_LANG=en` to choose.
After a command, it tells you when a new version is out (it checks at most once a day). Run `vibeplay update` to update, then run `vibeplay skill install` again. Set `VIBEPLAY_NO_UPDATE_CHECK=1` to turn off the check.

```sh
curl -fsSL https://github.com/second-state/vibeplay-sdk/releases/latest/download/install.sh | sh
rustup target add wasm32-unknown-unknown
vibeplay doctor               # checks what is missing and prints the command to fix it
vibeplay skill install        # gives Claude Code and Codex the instructions; other agents run `vibeplay skill`

vibeplay new star-catch && cd star-catch
vibeplay run                  # play in a window
vibeplay web                  # dist/star-catch.html: one file that plays in a browser and that you can send to anyone
vibeplay pack                 # dist/star-catch.vp: copy it into the games folder on a TF card
vibeplay pair 192.168.1.23    # pair with the handheld (turn on Console in Settings → System)
vibeplay push --watch         # send it to the handheld and open it; send again after each change
```

## What is in this repository

| Folder | What it is |
|---|---|
| `vibeplay/` | The library for games: screen, buttons, sound, sprites, tile maps, camera, music, saves, and a built-in English and Chinese pixel font |
| `cli/` | The `vibeplay` command line: start a game, play it in a window, run it from a key script, take screenshots, make a web version, pack it, push it to the handheld |
| `web/` | The web player. `vibeplay web` puts it and the game into one HTML file |
| `skill/SKILL.md` | The instructions for agents. `vibeplay skill` prints them |
| `templates/blank/` | The template that `vibeplay new` starts from: Star Catch |
| `examples/` | Four finished games and five small apps to copy from |
| `tools/` | Makes the built-in font (`make-font.py`) and draws the covers of the samples (`game-covers.py`, `covers/`) |

## Four sample games

- `courier`, Gale Courier: side-scrolling platformer, six stages.
- `thunder`, Thunder Strike: run-and-gun, four stages, pick one of two soldiers.
- `skyfire`, Skyfire: vertical shooter, four stages, a boss at the end of each.
- `ironcamp`, Iron Camp: top-down tank battle, twenty stages.

## Five sample apps

Not only games. These need only a few buttons and no network:

- `mathstar`, Math Star: math drills for kids. Ten questions, pick one of three answers, a star for each right one.
- `pixelpup`, Pixel Pup: a pixel dog that gets hungry in real time. Feed it with A, walk it with B. It sleeps at night.
- `deskclock`, Desk Clock: a big pixel clock with a fish tank under it, for next to your keyboard.
- `scorepad`, Score Pad: a score pad for 2 to 6 players, with undo and a die.
- `beatbox`, Beat Box: an 8-step beat maker with four rows and a tempo control.

`vibeplay run examples/courier` plays one in a window. `vibeplay web examples/courier` makes its web version.

To put a web version in your own page, use `<iframe src="courier.html?embed">`. Only the screen shows.
The outer page presses keys with `postMessage({ vgKey: "a", down: true })` and releases them with `down: false`.

## English and Chinese

The handheld system has two languages, English and Chinese. English is the default, and the person changes it in Settings.
A game asks for the current language with `vibeplay::full::lang()` and picks the text to draw:

```rust
use vibeplay::full::lang;
frame.text_center(&FONT, 70, lang().pick("PRESS START", "按 START 开始"), WHITE);
```

Ask each time you draw text. Do not keep the answer: the person can change the language from the menu while the game is paused, and the text must follow at once.
In `app.toml`, put the English name in `title` and the Chinese name in `title_zh`. The handheld home screen shows the one for the system language.
On your computer, add `--lang zh` to `vibeplay run` or `shot` to see the Chinese text.
A web version reads `?lang=zh` from its address. Without it, the browser language decides, and the page has a switch at the bottom. A page that embeds it sends `postMessage({ vgLang: "zh" })`.

A game does not have to use both languages. For a game in one language, write the text directly and do not use `lang()`. Put the name in `title` and leave out `title_zh`.
The Skill asks which languages you want before the agent starts the game.

## How an agent checks its own work

An agent cannot see a window, so the command line can run without one:

```sh
vibeplay shot --frames 60,300 --input s.txt          # saves a PNG at frames 60 and 300 for the agent to look at
vibeplay run --headless --frames 300 --input s.txt   # prints every note that plays
```

A key script has one entry per line. `0-29 right` holds right for the first 30 frames. `30 a` presses A at frame 30.
The screen, sound and button code is the same code that runs on the handheld. What you see on your computer is what the handheld shows.

## Putting games on the handheld

- **Wi-Fi**: on the handheld, open Settings → System and turn on Console. The screen shows an address and a 6-digit code.
  Run `vibeplay pair <address>` and type the code. The Console is off when the handheld leaves the box. The code changes each time the handheld starts, so pair again after a restart.
  Each time you push, the handheld asks on its screen. Push A to install, or B to skip.
  With `--watch`, turn on Developer mode too (Settings → System, then restart): the handheld then asks only for a new game, or one that replaces a game from the Market, so each change goes in without a button.
  Developer mode also opens debugging tools to your network, so turn it off when you finish.
  After that, `vibeplay push` packs the game, sends it and opens it. Push the same game again and the handheld swaps it in and keeps the saves. For a new game, the handheld asks once, and a person must press A.
- **TF card**: copy the `.vp` file from `vibeplay pack` into the `games` folder on the card (a folder named `游戏` also works). Put the card in and turn the handheld on to install it.
- **Market**: run `vibeplay login` once (you sign in with GitHub in a browser). Then `vibeplay publish` checks the game, runs it for 600 frames without a window, takes three screenshots and uploads it. It is in the Market at once, and other handhelds can install it.
  Each publish needs a higher `version`. `vibeplay status` shows your games. `vibeplay unpublish <name>` takes a game out of the Market.
  To share the source too, add `--source`. It sends only `Cargo.toml`, `Cargo.lock`, `app.toml`, `src/` and `assets/` (at most 2 MB compressed), and lists them first. The first time for each game, you type yes. The license is MIT unless you set `license` in `app.toml`.
- **Remix**: if a game in the Market shares its source, `vibeplay remix <name> [new-dir]` downloads the source and starts a new game of yours from it. The game records which version it came from. When you `publish` it, the Market shows the game it came from.
- **Wi-Fi on the handheld**: type the password with the D-pad in Settings.

A `.vp` file is a tar.gz with `app.toml`, `bin/<name>.wasm`, `bin/<name>.cwasm` (built for the handheld) and `assets/`.
For push and the TF card, `pack` also builds the `.cwasm` on your computer. The handheld does not use a `.cwasm` from a package: it builds its own from the `.wasm`. So old games do not need packing again.
A Market package has no `.cwasm`: the handheld builds it from the `.wasm`.

## What it is built on

Each game is a full-screen app on [QingOS](https://qingos.korekore.ai/). The library for apps (qapp) and the library that runs full-screen apps (qfull) are in [qingos-sdk](https://github.com/second-state/qingos-sdk). This repository uses them as git dependencies.

`Cargo.toml` pins qingos-sdk to one commit, so a game gets the same code each time it uses the same SDK version. When QingOS moves to a new commit of qingos-sdk, change `rev` here too ([AGENTS.md](AGENTS.md) has the release steps). The handheld uses a `.cwasm` only if the same wasmtime major version built it. If not, the handheld builds the game again from the `.wasm`.

## License

MIT. The built-in pixel font is Fusion Pixel Font (OFL-1.1). The full text is in `vibeplay/fonts/fusion-pixel-font/`.

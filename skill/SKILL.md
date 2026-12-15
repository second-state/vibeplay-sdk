---
name: vibeplay
description: Make pixel games and small apps for the VibePlay handheld (small apps are things that need only a few buttons, such as practice for children, virtual pets, desk clocks, score pads and music toys). 240×160, 256 colors, 60 frames a second, written in Rust and built to wasm. Use the vibeplay command line to start one, play it in a window, run it from a script, check your own screenshots, make a web version, pack it as a .vp, push it to the handheld, and publish it to the Market. Use this when a person wants to make a small game or an app for the handheld, change a game from another person, or asks how to write for VibePlay.
---

# Make VibePlay games and small apps

Games and small apps on the handheld are the same thing: a wasm module written in Rust, plus a manifest `app.toml`. The handheld calls it 60 times a second. Each time, it reads the keys, moves one step, draws one frame and plays sound.
Where this text says "game", it also applies to small apps. The section "Make a small app" has more rules for small apps.
Write, run and look at screenshots on the development computer. When the game is ready, make a web version for people to play, or push it to the handheld.

## Set up first

```sh
vibeplay doctor          # check what is missing, and get the command that installs it
```

If there is no Rust (the `cargo` command), install rustup first: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` (on Windows, see https://rustup.rs).
If there is no vibeplay command, install it: `curl -fsSL https://github.com/second-state/vibeplay-sdk/releases/latest/download/install.sh | sh`. On Windows, use the `cargo install` command in the notes of the latest release: https://github.com/second-state/vibeplay-sdk/releases/latest.
You also need the wasm32 target: `rustup target add wasm32-unknown-unknown`.

## Ask first: the language of the text in the game

Before you start, ask: "Which language do you want for the text in the game: English, Chinese, or both?" Do not ask if the request already says it. A person who writes to you in Chinese does not always want a Chinese game.
Only English and Chinese are possible now. If the person wants another language (for example Japanese), explain that the font and the system of the handheld have only these two, and ask them to choose one.

Follow the answer:

- **English only**: write the text on the screen directly in English, without `lang()`. In the manifest, write only `title` and delete the `title_zh` line. Take screenshots in English only.
- **Chinese only**: write the text on the screen directly in Chinese, without `lang()`. In the manifest, put the Chinese name in `title` and delete the `title_zh` line. Take screenshots in Chinese only.
  A Chinese character is 12 pixels wide, two times as wide as an English letter. If a line does not fit, break it or make it shorter.
- **Both**: write all text on the screen in both languages, with `lang().pick` (see "Language" below). In the manifest, put the English name in `title` and the Chinese name in `title_zh`. Take one set of screenshots in English and one in Chinese.

The template (`vibeplay new`) uses both languages. If you need only one, replace each `lang().pick(english, chinese)` in the template with the text in that language.

## A game from start to end

```sh
vibeplay new star-catch --title "Star Catch"     # start from the template: move with the D-pad, catch stars, a timer, a saved best score
cd star-catch
vibeplay run                                # play in a window (for a person)
vibeplay shot --frames 5,120 --input s.txt  # for you to look at: save a PNG at frame 5 and at frame 120
vibeplay run --headless --frames 300 --input s.txt   # for you to listen: print every tone
vibeplay web                                # dist/star-catch.html: one file that plays in a browser
vibeplay pack                               # dist/star-catch.vp: copy it into the games folder on the TF card
vibeplay pair 192.168.1.23 && vibeplay push # push to the handheld and open it (the Console must be on; press A on the handheld for each push)
```

`vibeplay help` shows all commands and options.

`new --title` changes `title` in the manifest and the name on the title screen. You must also do three things yourself:
- Write the name in the language from the first step. For both languages, uncomment the `title_zh` line in `app.toml`. For Chinese only, put the Chinese name directly in `title`.
- Change the other text in the code ("PRESS START", the score) to fit the new game.
- Replace the cover. The template has a general one (a night sky, stars, a small person).

For a small app, also start from the template and replace the star-catching part. Or start from the most similar sample app (see "Change a game from another person", for example `vibeplay remix scorepad my-score`).

## Check your work: always look at screenshots

You cannot see the window. After you change the drawing, take some screenshots and look at them with your image tool:

- Is the text clear? A character that the font does not have shows as an empty box.
- Are the colors correct? Is everything in the correct place?
- Take a screenshot of every screen: title, play, stage clear, game over. For both languages, take one set in English (the default) and one in Chinese (`--lang zh`). For one language, take only that set.

A key script has one entry on each line: `0-29 right` holds right for the first 30 frames, and `30 a` presses A at frame 30. Frames start at 0. Text after `#` is a comment.
Keys: `up down left right a b x y l1 r1 start select`. `shot --crop x,y,w,h` saves only one area.
To see the details of a small sprite (eyes, things of a few pixels), put `--crop` around it and add `--scale 6`. A full screen at 3 times is not clear enough.
With one frame number, `shot --out a.png` saves `a.png`. With more than one, it saves `a-5.png`, `a-120.png`.
`--data dir` gives the saves a place. When `run` opens a window, the default is `save/` in the game directory.
Without `--data`, `--headless` and `shot` cannot save (`vibeplay::save` returns false). For a screenshot such as "the title shows the best score", give a directory.
`save("best", bytes)` writes a file with the name `best` in that directory, with exactly those bytes. A run changes this directory. To start from the same save each time, copy a fresh one before each run.
A run with no window prints `tone_wav` as `frame N recording ms=…` and other tones as `frame N tone channel=… hz=…`. On a Chinese system, the command line prints these lines in Chinese. Set `VIBEPLAY_LANG=en` to get English.

Check the rules with unit tests: `cargo test`. In a test, make a `Game::default()`, call `keys.set(bits)`, then `step()`, and look at the state.
- **Call `set` every frame**: to hold a key, set the same bit each frame. To press the same key two times, put one frame of `set(0)` between them. If not, `pressed` does not see the second press.
- In tests, each thread has its own saves, tones and language, so tests that run together do not mix. For a clean save, start with `vibeplay::erase(name)`.
  `vibeplay::full::native::take_tones()` returns the tones that this thread played.
To find the exact frame for a jump, try the frames in a loop in a test, then write the result into the script.

## Make a small app

The handheld is also good for small things that need a few buttons and no typing. There is a sample of each type (see "Copy from the samples"):

- For children: mental arithmetic, word cards. Let them choose from a few answers (one on the left, one up, one on the right). Do not make them type numbers.
- Virtual pets: they get hungry, sleepy and older in real time.
- Things for a desk: a clock, a fish tank, a photo frame. The handheld stands next to the keyboard.
- For parties: a score pad, dice, drawing lots, a countdown.
- Music toys: a metronome, a step sequencer, the buttons as an instrument.

Write `kind = "app"` in the manifest, and the Market shows it in the Apps section.

Some things do not fit. Tell the person before you start:
- Things that need a lot of typing (notes, chat): the handheld has no keyboard, no touch screen and no microphone.
- Things that need the network (weather, stock prices): do not make these yet. The network needs `hosts` in the manifest, and none of the samples use it.

### Keys and screen

- **Each key means the same thing everywhere**: the D-pad selects, A confirms, B goes back or undoes, START starts, pauses or opens a menu, SELECT does something less important (roll the dice, change the set).
- **Put one line of small text at the bottom that says what the keys do on this screen**. Things for a desk (such as a clock, which needs no keys) are different: show the line only for a few seconds after the app opens and after a key press.
- **Use large text, and little of it**: the screen is only 240×160. Put one main thing on each screen.
  - For large numbers, you can use `FONT.sprite("12", color).scaled(3)`. The strokes use only rows 2 to 9 of the 12-pixel cell. When you make it larger, there is an empty area above, so calculate the vertical center yourself.
  - The 0 in the built-in font has a slash through it. For numbers that children read, or that people read from across a table, draw your own bitmap digits (`mathstar` and `deskclock` have them).
- **Repeat while a key is down** (scores, speed): the library does not have this. Count the frames yourself: move once at first, then after 24 frames move once every 8 frames, and faster after a longer time. Copy it from `scorepad`.
- **A menu on top of the main screen**: use a `mode` enum to separate "main screen", "menu" and "confirm box". Both `step` and `draw` look at the mode first. Copy it from `scorepad`.

### Time

- **`vibeplay::now()`** returns the local time `Time { unix, year, month, day, weekday, hour, minute, second, tz_offset }`. `weekday` 0 is Monday. You can call it every frame. Do not use `std::time`: wasm has no clock.
- **It is exact only to the second**. For something like a colon that blinks each second, record the frame where this second started.
- **The rules take a `Time` and do not read the clock**: call `now()` only once, in `every`, and pass it to `g.step(&now)`. Functions that calculate the state take a `&Time` (use `hour` for the time of day, and `unix` for how much time passed).
  In tests, make a time with `Time::at(unix, offset)`. `t.plus(8 * 3600)` is 8 hours later. On the development computer, `now()` reads the real clock, which a test cannot control. So do not call it in the rules.
- **How much time passed**: save the last `unix`, and subtract it the next time.
  - If you subtract every frame, one frame is less than a second and the rest is lost. Count in full minutes (or full seconds), and move the saved time forward only by the part that you used.
  - The app does not run when the lid is closed, the power is off or the person left the app. When it comes back, add all the time at once. Set a limit (for example 12 hours at most), and do nothing if the clock went back. Copy it from `pet.rs` in `pixelpup`.
- **Set the clock for screenshots**: `vibeplay shot --time 2026-11-14T07:30:00 ...`. After that, the clock moves one second every 60 frames, so the same keys give the same screenshot each time.
  - Take one screenshot with its own `--time` for the day, one for the night and one across midnight.
  - For "away for a long time": use the same `--data` directory. Run once with an early `--time`, then take the screenshot with a later `--time`. You do not need to calculate unix seconds.
- **On the handheld, the screen becomes darker after 5 minutes with no key press** (darker still at night). Things for a desk, such as a clock, continue to run, only darker. One key press makes the screen bright again.

### Saves

- **Save when the state changes**: a new score, a meal for the pet, a changed cell. While a key repeats, save every half second, and once more when the person lets go. For things that change with time (a pet), save after each step.
- Do not save every frame, and do not save only at exit: if the battery is empty or the lid is closed for too long, the app has no time to finish.
- If the save is bad (wrong version, wrong length), act as if there is none and start from the beginning. Do not panic.

### Sound

- On one channel, a new tone replaces the one that plays. If the snare and the hi-hat both use noise, only one of them can sound on a step. Choose one, or put them on different steps.
- `tone(channel, 0, 0, 0)` (0 milliseconds) stops the channel.
- The "frequency" of noise is the clock of the noise, not a pitch: higher values sound more like sand. Values for drums: for the kick, slide a triangle wave from 150 Hz to 55 Hz; for the snare, noise at 6000; for the hi-hat, noise at 16000.
- Slides and fades: the library has no envelopes. Call `tone` again each frame with a new frequency or volume.
- `music.play` stops the tune that plays. For a short tune of a few notes, use a `Song` that does not loop. For a single note, use `music.sfx`.
- **Things that follow a speed (BPM)**: one cell of a `Song` must be a whole number of frames. At 120 BPM, half a beat is 15 frames, but a sixteenth note is 7.5 frames and does not fit. Keep the remainder yourself: each frame, add `bpm × steps per beat`, and move one step when the sum reaches 3600. Copy it from `beatbox`.
- `full::hz(note)` turns a MIDI note number into a frequency.

## What you use to write a game (`vibeplay::full`)

This is the common part. For all functions, read the source: `vibeplay::full` is `qapp::full` in qingos-sdk.
After the first build of a game, the source is in `~/.cargo/git/checkouts/qingos-sdk-*/<commit>/qapp/src/full.rs` and in `full/` below it.
If there is more than one copy, look for the commit on the qingos-sdk line in the `Cargo.lock` of the game.

- **Screen** `Frame`: 240×160, one byte for each pixel, which is an index into the palette. The palette has 256 entries: `frame.palette[index] = [r, g, b]`.
  `clear`, `set`, `rect`, `blit(&sprite, x, y, flip)`, `frame_rect`. Call `frame.show()` once at the end of each frame.
- **Keys** `Keys`: call `keys.read()` once at the start of each frame. `held` (the key is down), `pressed` (it went down in this frame), `released`.
  The keys are `key::UP`, `DOWN`, `LEFT`, `RIGHT`, `A`, `B`, `X`, `Y`, `L1`, `R1`, `START`, `SELECT`. The menu key belongs to the handheld, and the game does not get it.
- **Sprites** `Sprite::art(&["..yy..", ".yooy."], &[('y', 11), ('o', 13)])`: drawn with characters. `.` and palette index 0 are transparent.
  `scaled(k)` makes it larger. `recolor(&[(old, new)])` changes colors (a white flash after a hit). A change to 0 makes it transparent.
- **Maps** `TileMap::parse(&rows, 16, |character| tile)`: a tile is 16 pixels, and the screen is 15×10 tiles. `draw(&mut frame, &tiles, &cam)`. Use `hits(x, y, w, h, |tile| solid?)` for collisions.
- **Camera** `Camera::follow(x, y, world_width, world_height)`: it moves only when the hero leaves the middle area of the screen. `to_screen`, `sees`.
- **Text** `vibeplay::FONT`: 12 pixels high, with English and the common Chinese characters. `frame.text(&FONT, x, y, "STAGE 1", color)`, `text_center`, `text_outlined` (adds an outline, for text on a busy background).
  Large text: `FONT.sprite("TITLE", color).scaled(3)`, then `blit`.
  It has these symbols: `← ↑ → ↓ ★ ▲` (the arrows are 12 pixels wide). It does not have `▶ ♥`: draw them as sprites. If you are not sure, take a screenshot: a missing character is an empty box.
- **Sound**: four channels. `Square1` and `Square2` are square waves, `Triangle` is a triangle wave, `Noise` is noise (a higher frequency sounds more like sand).
  `tone(channel, frequency, milliseconds, volume)`. Short recordings: `tone_wav(&wav)`, 16-bit PCM, 2 seconds at most. They play together with the channels.
- **Music**: `Track::parse(channel, volume, "C4 E4 G4:2 r A#3")`, `Song::new(frames_per_cell, loop, tracks)`, `music.play(song)`, and `music.tick()` each frame.
  Sound effects `music.sfx(channel, frequency, milliseconds, volume)`: the music on that channel stops for a moment, then continues.
- **Language** `vibeplay::full::lang()`: the system language, English or Chinese. The default is English. Use it only when the person wants both languages (see "Ask first"). Write the text on the screen in both: `lang().pick("GAME OVER", "游戏结束")`.
  Ask for it each time you draw text. Do not keep it in the game state, because a person can change the language during a pause. An English letter is 6 pixels wide and a Chinese character is 12. Take screenshots in both to make sure that the text fits.
  In the manifest, put the English name in `title` and the Chinese name in `title_zh`. In tests, change it with `vibeplay::full::native::set_lang(Lang::Zh)` (only for this thread).
- **Time**: `vibeplay::now()`, see "Make a small app".
- **Saves**: `vibeplay::save("best", bytes)`, `vibeplay::load("best")`, `vibeplay::erase`. On the handheld, they stay in a place for this game only. In a browser, they stay on that computer.
- **Log**: `vibeplay::log("…")`. `vibeplay run` prints it in the terminal.

## The skeleton

The template looks like this. All state is in one `Game`:

```rust
static GAME: Mutex<Option<Game>> = Mutex::new(None);
vibeplay::main!(|app| {
    app.every(|| {
        let mut g = GAME.lock().unwrap();
        let g = g.get_or_insert_with(Game::default);
        g.keys.read();
        g.step();   // move, check collisions, play sound
        g.draw();   // draw
        g.frame.show();
    });
});
```

A small app that uses the time reads the clock once at the start of each frame and passes it on:

```rust
    app.every(|| {
        let now = vibeplay::now();
        let mut g = GAME.lock().unwrap();
        let g = g.get_or_insert_with(|| Game::load(&now));   // read the save, and add the time that passed while the app was closed
        g.keys.read();
        g.step(&now);
        g.draw(&now);
        g.frame.show();
    });
```

## Conventions

- **Manifest** `app.toml`: `name` is in lowercase English, the same as the directory name. Do not change `screen = "full"` and `rate_hz = 60`.
  `cover` is the cover on the home screen of the handheld: a 96×80 PNG in `assets/`. Draw one; do not use a screenshot. Do not write the name on the cover: the home screen shows the name below it, in the system language.
  The covers of the samples are drawn pixel by pixel with Python and Pillow (`pip install pillow`). The covers of the games are in `tools/game-covers.py`, and those of the small apps are in `tools/covers/<name>.py`.
  Most files in `tools/covers/` work alone: copy one and change it (`scorepad.py` also needs `tools/game-covers.py`). Digits and clock faces on a cover count as pictures, so you can draw them.
- **Palette**: give each index a name (`const INK: u8 = 1;`) and use only the names when you draw. Index 0 is the background.
- **Version**: the one that counts is `version` in `app.toml` (the Market and the handheld use it). Ignore the version in `Cargo.toml`.
- **Positions** are integers (for example 1/16 pixel), not floating point. Write your own random numbers, and start each game from the same number. Then the same keys give the same result each time, and screenshots and tests are stable.
  But it is boring if the questions or the stages are the same each time the app opens. Mix the saved number of games and the number of frames spent on the title into the seed. The same keys still give the same result.

Only for games:
- **The hero** is about 16×16. An animation is a few sprites in turn: two for walking, one for jumping.
- **Sound**: put the melody on `Square1`, the bass on `Triangle` and the drums on `Noise`. Put effects on `Square2`, or use `sfx` to borrow a channel. Use different pitches for a jump, a pickup and a hit.
  For a sound like an explosion, make a short WAV of noise that becomes quieter in code, and play it with `tone_wav`. The library does not have one. Copy `boom_wav` from `skyfire`.

## Copy from the samples

https://github.com/second-state/vibeplay-sdk/tree/main/examples has four finished games. Copy what you need.
After the first build of a game, the samples are also on this computer, and you can read them without a network: `~/.cargo/git/checkouts/vibeplay-sdk-*/<commit>/examples/`.

- `courier`: a side-scrolling platform game. Tile maps, a camera that follows, gravity, jumping on enemies, a boss.
- `thunder`: a side-scrolling shooter. Bullets, shooting in eight directions, many things on the screen, music and explosions at the same time.
- `skyfire`: a vertical plane shooter. A map that scrolls, a script for the enemies, many bullets, bosses with several parts to hit, bombs.
- `ironcamp`: a tank game seen from above. A grid map, walls that break, paths for the enemies, twenty stages.

The sample small apps:

- `mathstar`: mental arithmetic for children. Choose one of three answers, get a star for a correct one, two levels, saves the best result.
- `pixelpup`: a virtual pet. It gets hungry in real time, sleeps at night, eats, goes for walks, and adds the time that passed while the app was closed.
- `deskclock`: a clock with large digits and a fish tank. Reads the time, 12-hour and 24-hour clock, remembers the settings.
- `scorepad`: scores for a party. Several players, add and subtract points, repeat while a key is down, change the player, saves that are not lost.
- `beatbox`: an eight-step sequencer. Turn notes on and off in a grid, four channels, change the speed, save the beat.

## Original work

- Make something in the style of that time, not a copy of one game from that time. The same is true for small apps: make your own virtual pet, not one with the look and the name of an existing product. Make the characters, stages, graphics and music yourself.
- If a person asks you to copy an old game exactly, explain this rule first, then offer an original version.
- Draw the pixel art yourself with characters. Do not take pictures from the web. Write the tunes yourself, and do not write down one that you have heard.

## Push to the handheld

- On the handheld, turn on the Console (Settings → System). The screen shows an address and a 6-digit code.
- Run `vibeplay pair <address>` and type the code. The code changes each time the handheld starts, so pair again after a restart. `vibeplay push` packs the game, sends it and opens it. For each push, a person must press A on the handheld before it installs: tell the person before you push.
- `--watch` pushes again after each change. For this, ask the person to turn on Developer mode (Settings → System, it starts after a restart). Then the handheld asks only for a new game, or to replace a game from the Market. Remind the person to turn off Developer mode at the end.
- If you push the same game again, it replaces the old one and the saves stay. For a new game, the handheld asks once if it should install it, and a person must press A.
- Without Wi-Fi: copy the `.vp` from `vibeplay pack` into the `games` folder on the TF card. Put the card in and turn the handheld on to install it.

## Publish to the Market

In the Market, people publish games and install games from other people. A published game is listed at once, and other handhelds can install it when they open the Market.

- The first time, a person must do two things that an agent cannot do: `vibeplay login` (type a code in the browser to log in to GitHub), and agree to the terms in the terminal at the first `publish` (type yes).
- The manifest needs a `description` (one or two sentences for the Market; you can add `description_zh`) and a `cover`. The name cannot be the same as a preinstalled game.
- Write `langs = ["en"]` or `["en", "zh"]` in the manifest: the languages of the text in the game. Only en and zh are possible.
- For an app (not a game), write `kind = "app"` in the manifest: the Market has a Games section and an Apps section. Without it, it is a game.
- `vibeplay publish` first checks the manifest on this computer, runs 600 frames with no window and takes three screenshots. Then it packs and uploads the game. If there is an error, do what the message says.
- Each time you publish, `version` must go up (0.1.0 → 0.1.1). You cannot take a bad version back: publish a higher one.
- `vibeplay status` shows if the game is listed, how many installs it has, and why the last version did not pass. `vibeplay unpublish <name>` removes it from the Market. Handhelds that have it can still use it.
- The Market refuses games that need the mcu, games that contain a persona, and games that need the network but have no `hosts`. One account can publish 20 times a day at most.
- Sharing the source is the decision of the author. Add `--source` only if the person says that they want to share it. Do not decide for them.
  - It takes only `Cargo.toml`, `Cargo.lock`, `app.toml`, `src/` and `assets/`, 2 MB at most after compression. It refuses hidden files and strings that look like a key.
  - The first time a game shares its source, a person must agree in the terminal (type yes), and an agent cannot do it. For later versions, it only lists the files.
  - The default license is MIT. If the person wants another one, write its SPDX name in `[app]` in the manifest, for example `license = "Apache-2.0"`.

## Change a game from another person

Anyone can make their own version of a Market game that has public source. If a person says "change skyfire from the Market into …", do this:

- `vibeplay remix skyfire <new-name>`: download the source of the latest version of skyfire and start a new game. The directory name is the new name. The default is `skyfire-remix`.
  If the author did not share the source, you cannot change the game. Tell the person.
- The new game already has its name and version (0.1.0), and the manifest has `from = "skyfire@0.1.1"`. Do not delete this line: the Market uses it to show that the game comes from skyfire.
- Keep the original license (`license` in the manifest). Do not change it, unless the person asks for it and the original license permits it.
- Make the changes that the person asks for, check them with `vibeplay run` and `shot`, and `push` to the handheld for the person to play.
- Run `publish` only when the person says so. Before that, change `title` and `description` to those of the new game, and change the cover too if you can. If not, the Market has two games with the same name.

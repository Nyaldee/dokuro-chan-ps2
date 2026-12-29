# Game ni Natta yo! Dokuro-chan: Kenkou Shindan Daisakusen — PC port

<p align="center">
  <img src="dokuro-chan.webp" alt="ぴぴるぴるぴるぴぴるぴ〜♪" width="200">
</p>

English · [Français](README.fr.md) · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

Unofficial Windows and Linux port of *Game ni Natta yo! Dokuro-chan \~Kenkou Shindan Daisakusen\~* (ゲームになったよ！ドクロちゃん ～健康診断大作戦～, PS2, 2005). It is rewritten in Rust from the decompiled code: the same game, with the original's bugs fixed.

The whole game is there: the story and its endings, the five minigames, the challenge mode, the bonus scenario, the album, the options, the saves and the movies. The game stays in Japanese.

> [!IMPORTANT]
> **No game file is provided.** You need your own copy of the original.

## Getting started

1. Put the disc image of your game (Japanese version, SLPM-66186; the `.iso` file, whatever its name) next to `dokuro_chan_ps2.exe` (`dokuro_chan_ps2` on Linux).
2. Run the program. There is nothing to extract or install.

The first launch checks the image, which takes a few seconds. If it is refused, `python Tools/crc32.py <file>` should print `B9F5F0C5`.

## Controls

| | Keyboard | Mouse | Gamepad (Xbox) |
|---|---|---|---|
| ○ Confirm, next page | Enter or Z | Left click, wheel down | A |
| × Back, hide the text | Backspace or X | Right click | B |
| □ Story menu | Escape or C | | X |
| △ Skip | V, or hold Ctrl | | Y |
| Move | Arrow keys | Hover | D-pad or left stick |
| L1 History | Q | Wheel up | LB |
| R1 Skip read pages, or everything | W | | RB |
| Start Auto mode, stop a movie | Space, or A in the story | | Start |

L2 and R2 are A and S, or the triggers. Alt+Enter or F11: fullscreen. Start + Select: quit.

## How to play

Read the story, pick your answers, and win the minigames that come up along the way. Each one, once played, can be replayed from Sakura's room.

| Minigame | Goal | Controls |
|---|---|---|
| **ドクロちゃん捕縛アミ** (the net) | Empty Dokuro's gauge within 40 seconds; a miss refills it | Direction to aim at a bush (L1, R1, L2, R2 for the corners), ○ to strike |
| **アドバンスド徒競走** (the race) | Reach the goal before Dokuro | Mash ○ to run, ↑ to jump, ↓ to slide |
| **水着で神経衰弱** (the memory game) | Get to 8 points first: 2 per pair, 1 for the joker | Directions and ○ |
| **桜くん私物キャッチ** (the belongings) | Last 50 seconds: catch the items, avoid the bombs | ← → |
| **バッティングエスカリボルグ** (the bat) | Go past 600 m in one of three tries | ○ to stop each gauge: power at the top, timing in the middle, angle at 45° |

See one ending to unlock the challenge mode: the five minigames in a row, harder. Earn 100 points there to unlock the bonus scenario.

## Fixed bugs

The port fixes 8 mistakes of the original, among them:

- information messages that vanished at once instead of shrinking;
- a failed challenge that did not darken the screen;
- a sound effect that came back from the previous game and never stopped;
- a cursor that jumped to the wrong option;
- the auto mode sign, cut off at the bottom.

The difficulty has not changed: the minigames are checked frame by frame against the original code. The full list is in [docs/moteur.md](docs/moteur.md) (in French).

## Saves

The save file is `Documents\My Games\Game ni Natta yo! Dokuro-chan Kenkou Shindan Daisakusen\save.json` on Windows, and in `~/.local/share` on Linux. With a `portable.txt` file next to the program, it goes to a `saves` folder next to it.

To keep the disc image elsewhere, choose it with the Browse button that appears when it is not found (on Linux, write its path in `"assets"` → `"path"`).

## Building

With [Rust](https://rustup.rs) (stable), run `build.bat` on Windows, or `./build.sh` on Linux (which also needs `pkg-config` and `libasound2-dev`). `build_linux.bat` makes the Linux version from Windows, with WSL. The archive is written to `target/`.

[docs/](docs/) holds the study of the original game (in French), and [Tools/](Tools/README.md) the tools used for it.

## Credits and license

The game (2005) is based on the novels by Masaki Okayu, published by Idea Factory and developed by Design Factory. All rights belong to their respective owners; this port is not affiliated with them.

Port: Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), Anthropic's AI, contributed to the code.

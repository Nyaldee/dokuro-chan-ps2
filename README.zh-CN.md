# Game ni Natta yo! Dokuro-chan: Kenkou Shindan Daisakusen — PC 移植版

<p align="center">
  <img src="dokuro-chan.webp" alt="ぴぴるぴるぴるぴぴるぴ〜♪" width="200">
</p>

[English](README.md) · [Français](README.fr.md) · [日本語](README.jp.md) · 简体中文

PS2 游戏《ゲームになったよ！ドクロちゃん ～健康診断大作戦～》（2005 年）的非官方 Windows / Linux 移植版。本移植根据反编译的代码用 Rust 重写：游戏内容不变，并修正了原版的 bug。

整个游戏都可以游玩：剧情及其所有结局、五个小游戏、挑战模式、奖励剧本、相册、选项、存档和影片。游戏文字仍为日语。

> [!IMPORTANT]
> **不包含任何游戏文件。** 你需要自备原版游戏。

## 开始游戏

1. 将游戏的光盘镜像（日版，SLPM-66186；`.iso` 文件，文件名任意）放在 `dokuro_chan_ps2.exe`（Linux 上为 `dokuro_chan_ps2`）旁边。
2. 运行程序。无需解压或安装。

首次启动时会校验镜像，需要几秒钟。如果镜像不被接受，请确认 `python Tools/crc32.py <文件>` 的结果是否为 `B9F5F0C5`。

## 操作

| | 键盘 | 鼠标 | 手柄（Xbox） |
|---|---|---|---|
| ○ 确认、下一页 | Enter 或 Z | 左键、滚轮向下 | A |
| × 返回、隐藏文字 | Backspace 或 X | 右键 | B |
| □ 剧情菜单 | Escape 或 C | | X |
| △ 快进 | V，或按住 Ctrl | | Y |
| 移动 | 方向键 | 悬停 | 十字键或左摇杆 |
| L1 历史记录 | Q | 滚轮向上 | LB |
| R1 跳过已读 / 全部跳过 | W | | RB |
| Start 自动模式、停止影片 | Space，剧情中也可用 A | | Start |

L2 和 R2 为 A 和 S，或扳机键。Alt+Enter 或 F11 切换全屏，Start + Select 退出。

## 玩法

阅读剧情，选择回答，并赢下途中出现的小游戏。玩过的小游戏可以在樱的房间里重玩。

| 小游戏 | 目标 | 操作 |
|---|---|---|
| **ドクロちゃん捕縛アミ**（捕网） | 40 秒内清空朵库萝的槽；挥空会让槽回升 | 方向键瞄准草丛（四角用 L1、R1、L2、R2），○ 挥网 |
| **アドバンスド徒競走**（赛跑） | 比朵库萝先到终点 | 连按 ○ 奔跑，↑ 跳跃，↓ 滑铲 |
| **水着で神経衰弱**（翻牌配对） | 先得 8 分：一对 2 分，鬼牌 1 分 | 方向键和 ○ |
| **桜くん私物キャッチ**（接物品） | 坚持 50 秒：接住物品，避开炸弹 | ← → |
| **バッティングエスカリボルグ**（击球） | 三次尝试中有一次超过 600 m | 用 ○ 停下每个槽：力量停在顶端，时机停在中间，角度停在 45° |

看过一个结局后会开放挑战模式：连续进行五个难度更高的小游戏。在其中获得 100 分即可开放奖励剧本。

## 修正的 bug

本移植修正了原版的 8 处错误，例如：

- 提示消息一下子消失，而不是逐渐缩小；
- 挑战失败时画面没有变暗；
- 上一局游戏的音效重新响起，且永不停止；
- 光标跳到错误的选项上；
- 自动模式标志的底部被切掉。

难度没有改动：小游戏已逐帧与原版代码对照验证。完整列表见 [docs/moteur.md](docs/moteur.md)（法语）。

## 存档

存档文件在 Windows 上为 `Documents\My Games\Game ni Natta yo! Dokuro-chan Kenkou Shindan Daisakusen\save.json`，在 Linux 上位于 `~/.local/share` 中。如果在程序旁边放一个 `portable.txt` 文件，存档会保存到旁边的 `saves` 文件夹。

如需把光盘镜像放在别处，找不到镜像时点击 Browse 按钮选择即可（在 Linux 上，请在 `"assets"` → `"path"` 中填写其路径）。

## 构建

安装 [Rust](https://rustup.rs)（stable）后，在 Windows 上运行 `build.bat`，在 Linux 上运行 `./build.sh`（还需要 `pkg-config` 和 `libasound2-dev`）。`build_linux.bat` 可在 Windows 上通过 WSL 构建 Linux 版。压缩包生成在 `target/` 中。

[docs/](docs/) 是对原版游戏的研究（法语），[Tools/](Tools/README.md) 是研究所用的工具。

## 致谢与许可证

游戏（2005 年）改编自 Masaki Okayu（おかゆまさき）的小说，由 Idea Factory 发行，Design Factory 开发。一切权利归各自的权利人所有，本移植与其无任何关联。

移植版：Copyright (C) 2026 Nyaldee，[GNU GPL v3.0](LICENSE)。Anthropic 的 AI [Claude](https://claude.com) 参与了代码编写。

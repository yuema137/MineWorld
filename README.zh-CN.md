# MineWorld

[English](README.md) | 简体中文

> 本文是英文 [`README.md`](README.md) 的中文镜像。两者如有出入，以英文版为准。

[![CI](https://github.com/yuema137/MineWorld/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yuema137/MineWorld/actions/workflows/ci.yml)
[![许可证：MITNC-1.0](https://img.shields.io/badge/license-MITNC--1.0-b8792b?style=flat-square)](LICENSE)
![支持 macOS、Linux、Windows](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-5b6470?style=flat-square)
![状态：pre-alpha](https://img.shields.io/badge/status-pre--alpha-a46a00?style=flat-square)

**MineWorld 是一个源码公开的框架，用可安装的部件搭建持久的、活的世界。** 一个人们在里面工作、吃饭、聊天、
记事、睡觉的小镇，不是写成一整个程序，而是用包（pack）拼起来的：一个包管对话，一个包管钱，一个包管工作，
一个包管食物，等等。换一组包，就得到另一个世界，底下的引擎不变。

同一个世界有两种用法：

- **玩。** 用 2D 或 3D 客户端走进去，一个人玩、和朋友一起玩，或者和 AI agent 一起玩；agent 遵守的规则和你完全一样。
- **研究。** 无头运行（完全不要图形），当作社会模拟：固定随机种子，每个事实都有完整记录，并有工具读出每个人做了什么、看到了什么。

两种用法在同一个服务器上跑同一套规则。而且世界从不依赖语言模型：拔掉所有模型，小镇照样靠简单规则活着。

<p align="center">
  <img src="docs/assets/readme/one-world-three-players.webp" alt="同一时刻的一个小镇和三个玩家：Bob 在 2D 客户端里，Vera 在 3D 客户端里走进咖啡馆，一个脚本 agent 通过 MCP 读取同一个世界" width="100%">
  <br><sub>一个小镇，同时三个玩家：一个在 2D，一个在 3D，还有一个 AI agent。
  <a href="https://github.com/yuema137/MineWorld/releases/download/promo-v2.2/mineworld-intro-v2.2.mp4">▶ 观看三分钟介绍视频</a>。</sub>
</p>

## 基本想法

MineWorld 把一个世界分成三份工作：

```text
Simulation creates reality.     服务器和它的规则决定什么是真的。
Controllers propose actions.    驱动一个人的东西只能提出想做什么。
Presentation observes reality.  2D 和 3D 客户端只负责显示真实发生的事。
```

下文会用到几个词：

- **Person**（人）是世界里的某个人，比如咖啡师 Alice。
- **controller**（控制器）决定一个 Person 下一步想做什么。它可以是键盘前的真人、简单规则、权衡这个人各种需要的
  “motivated”控制器、语言模型，或者外部的 AI agent。
- **System**（系统）负责规则的一个领域，比如对话、钱或睡眠。它以 **System Pack** 的形式发布，由世界安装。
- **World Pack** 是一个世界自己的内容：它的地点、它的人，以及它用哪些 System Pack。
- **kernel**（内核）是底下那个小引擎。它懂时间、空间、事件和存档，但不知道钱或工作是什么。

**一个动作，从头到尾。** Vera 站在咖啡馆门口，请求和 Alice 说话。她的客户端什么也不决定，只把一个请求
（*action intent*，动作意图）发给服务器。对话 System 检查自己的规则后拒绝：`too_far_away`（太远了）。
Vera 走到柜台前再请求一次。这次 System 接受了，把这个事实（*event*，事件）记进世界的日志，于是每个客户端，
不管 2D 还是 3D，都显示同一段对话。即使服务器崩溃，日志还在，世界从日志接着运行。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/action-life-zh-dark.svg">
  <img src="docs/assets/readme/action-life-zh-light.svg" alt="一个动作的一生：意图，由拥有它的 System 裁决，成为事件，写入事件日志，被观察到。被拒绝的意图什么也不改变，并返回原因。" width="100%">
</picture>

**同一个世界，不同的包。** 因为规则都在包里，新世界靠组合包来做，而不是改引擎：

- **Social Café**：一个小镇，人们在里面走路、坐下、聊天。
- **Market Town**：同样的人和地点，再加上物品、钱、商店、工作和食物的包。于是咖啡馆卖咖啡，人们挣工资。
  内核改动为零行。
- **Lakeside**：一个湖边村庄，完全用现成的包搭成，其中包括一个在另一个仓库里写的钓鱼包。

<p align="center">
  <img src="docs/assets/readme/compose-packs.webp" alt="Social Café 里你自己的菜单（走、坐），旁边是装了经济包的 Market Town（买咖啡、蛋糕等）；然后是 Lakeside，一个第三方钓鱼包给 Nils 的菜单加上了钓鱼" width="100%">
</p>

控制器也是一样：把 Alice 从规则切换成语言模型，只是决策文件（世界里说明每个 Person 由哪个控制器驱动的清单）里的一行。Alice 还是同一个 Person，历史不变，
变的只是驱动她的东西。

## 试一试

### 1. 无头运行一个世界（只需要 Rust）

安装 [Rust](https://rustup.rs)，正确的版本会自动装好。然后：

```sh
git clone https://github.com/yuema137/MineWorld && cd MineWorld
cargo run -p mineworld-cli -- run worlds/market-town --headless --seed 7 --days 3 --save ../market-town-run
```

这会构建 `mineworld` 命令，并把 Market Town 运行三天游戏时间，不要图形、不要网络、不要语言模型。
它每模拟一天打印一行，然后打印人们请求做了什么、每个人走动和说话的次数，以及 `faults 0`（具体数字会随世界内容的改动而变化）：

```text
[mineworld] run Market Town (market-town): seats alice, bob, carol, …; seed 7; to day 3; …
day 1  revision 2661  facts 3842
day 2  revision 5300  facts 7359
day 3  revision 8021  facts 11021
requests   buy accepted 47
requests   eat accepted 109
requests   sleep accepted 34
requests   talk accepted 396
…
activity   days 1-3  alice move 558 talk 27  bob move 619 talk 30  carol move 441 talk 42  …
faults     0
```

用同一个种子再跑一次，得到的是同一个世界。然后读出发生了什么：

```sh
cargo run -p mineworld-cli -- inspect ../market-town-run --last 5     # 最新的事实，每条都有起因
cargo run -p mineworld-cli -- biography worlds/market-town --save ../market-town-run --person alice
```

只想做模拟？一个约 33 MB 的稀疏克隆（只检出你需要的文件夹的 Git 克隆）可以跳过美术资源和 3D 工具：
[`docs/HEADLESS_INSTALL.md`](docs/HEADLESS_INSTALL.md)。

### 2. 走进去（需要 Godot 和 Git LFS）

再安装 [Godot 4.7](https://godotengine.org)（放在 `PATH` 上）和 [Git LFS](https://git-lfs.com)，
3D 人物模型存放在 Git LFS 里。在你的克隆里：

```sh
git lfs install && git lfs pull
./mineworld-2d               # 2D 的 Market Town：点击走路，点击一个人打开菜单
./mineworld-slice --world    # 3D 的咖啡馆：走进去，在柜台按 E 和 Alice 说话
```

这两个命令适用于 macOS 和 Linux。Windows 请看[指南第 06 章](docs/guide/06-play-it.zh-CN.md)。

### 3. 搭你自己的世界

[指南](docs/guide/README.zh-CN.md)一步步搭一个小世界：两个房间、三个人和一家店。指南里的每条命令都由 CI 在
macOS、Linux 和 Windows 上运行。或者用几句话描述一个世界，让你自己的编程 agent 来搭：
[`docs/onboarding/`](docs/onboarding/README.zh-CN.md)。

## 现在能用什么

✅ 在 `main` 上可用并经过测试 · 🚧 正在做

| 方面 | 状态 |
| --- | --- |
| **无头模拟** | ✅ Market Town 只靠规则控制器就能活几个月的游戏时间：人们睡觉、工作、领工资、买食物吃（以千卡计），还会聊天。同一个种子，同一个结果。崩溃后存档能接着运行；`inspect`、`biography`、`perceived` 和 `replay` 读取存档。 |
| **研究工具** | 🚧 实验运行器（参数扫描、重复运行）和数据导出，排在社会模拟里程碑之后。 |
| **2D 客户端** | ✅ Market Town：走路、说话、邀请、购买、赠送和吃东西，全部通过服务器提供的菜单。 |
| **3D 客户端** | ✅ Social Café 和 Market Town：走、跑、跳、进入建筑、说话、购买。🚧 坐下和站起；在 Market Town 通过启动时间检查之前，3D 启动器打开的是 Social Café；Lakeside 的 3D。 |
| **控制器** | ✅ 规则、motivated、语言模型（本地或在线）、真人或外部 agent，每个 Person 单独选择。 |
| **agent 当玩家** | ✅ 一个 Python 库和一个 MCP 服务器（MCP 即 Model Context Protocol，是 AI agent 调用外部工具的方式），所以 Claude Code 等 agent 和人遵守同样的规则来玩（[`clients/agent`](clients/agent/README.md)）。 |
| **一起玩** | ✅ 邀请码、断线重连，以及一个没人在线时也继续活着的托管小镇。 |
| **包** | ✅ 对话、关系、物品、商店、工作、食物、睡眠、天气等 System Pack，其中一个来自另一个仓库；每个世界的规则以数据形式写在它的 Interaction List 里，这是一组说明谁可以在哪里对谁做什么的文件。 |
| **下载** | 🚧 macOS、Windows 和 Linux 的开箱即用版本随第一个发布版提供。 |
| **第一个里程碑** | 🚧 分成两部分：MVP-0A 无头社会模拟，MVP-0B 可玩的小镇（[`docs/MVP.md`](docs/MVP.md) §13）。 |

每个里程碑必须展示什么，列在 [`docs/MVP.md`](docs/MVP.md) §13；按能力记录的历史证据日志（2026 年 10 月）是 [`docs/MVP_STATUS.md`](docs/MVP_STATUS.md)。第一个小镇之后的路线图，从火车连接的
多个地区到市场和制度，见 [`docs/VISION.md`](docs/VISION.md) §5。

## 接下来去哪

| 我想…… | 阅读 |
| --- | --- |
| 了解 MineWorld 为什么存在、它不是什么 | [`docs/VISION.md`](docs/VISION.md) |
| 学习这些词（Person、Place、System、Controller……） | [`docs/CORE_CONCEPTS.md`](docs/CORE_CONCEPTS.md) |
| 看各部分如何组合在一起 | [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) |
| 手动搭一个世界 | [指南](docs/guide/README.zh-CN.md) |
| 让 agent 根据一段描述搭世界 | [`docs/onboarding/`](docs/onboarding/README.zh-CN.md) |
| 不要图形，只跑模拟 | [`docs/HEADLESS_INSTALL.md`](docs/HEADLESS_INSTALL.md) |
| 写一个包 | [`docs/MODULE_SPEC.md`](docs/MODULE_SPEC.md) |
| 查每个设置和命令 | [自动生成的参考](docs/reference/README.md) |
| 给人接上语言模型 | [`cognition/lm-controller`](cognition/lm-controller/README.md) |
| 用程序或 AI agent 来玩 | [`clients/agent`](clients/agent/README.md) |
| 浏览全部文档 | [`docs/`](docs/README.md) |

## 参与贡献

请先读 [`CLAUDE.md`](CLAUDE.md) 和 [`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md)，它们说明改动如何
规划、评审和检查。技术栈：Rust、Godot 4.7、Python、SQLite 和 Model Context Protocol。如果你希望这样的世界存在，
点一个 ⭐ 能帮更多人找到这个项目。

## 许可证

MITNC-1.0，但 `clients/3d-spike/tools/blender/` 里的 Blender 脚本除外：它们使用 Blender 的 GPL 接口，因此是
GPL-2.0-or-later。有两类随附文件保留各自的条款，不受 MITNC-1.0 覆盖：Noto Sans SC 字体，采用 SIL Open Font License 1.1；
以及用 CMU 动作捕捉数据制作的 3D 坐下动画，可用于研究和商业产品，但不得直接转售。其他第三方美术资源是 CC0。每一份美术资源的来源，包括用 AI 工具制作的部分，都列在
[`NOTICE`](NOTICE) 里。`docs/images/readme/` 和 `docs/assets/readme/` 里的截图、短片和图表是为本项目制作的；
短片剪自[介绍视频](https://github.com/yuema137/MineWorld/releases/tag/promo-v2.2)，视频旁白是 AI 生成的声音。

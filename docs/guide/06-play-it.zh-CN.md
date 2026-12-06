# 06 进去玩

这一章你会把 Corner Shop 开起来，用 2D client 以 Ben 的身份走进去。你玩的时候，世界不会停：
Ana 和 Cai 照常过他们的一天，Ben 的一天由你来过。

这一页翻译自英文原文 [06-play-it.md](06-play-it.md)。两边不一致时，以英文为准。

<!-- guide: continues 05-one-shop -->

接着用[第 05 章](05-one-shop.zh-CN.md)的 `corner-shop` 文件夹。

跑教程的测试会检查第 6.1 和 6.2 步。第 6.3 和 6.4 步要有一个开着的 server、要开窗口、要有人坐在键盘前，
所以由你自己检查。

### Step 6.1 — 看看你能玩谁

玩家能操控的人叫 **seat**。Corner Shop 有三个 seat：`ana`、`ben` 和 `cai`。

**照着做。**

```console
$ mineworld validate corner-shop
...
  seats      ana, ben, cai
  settlement none
...
corner-shop is a valid World Pack.
```

**你应该看到**这三个 seat。

### Step 6.2 — 给你的世界配上远景

世界总是带着**远景**画出来的：在你能走到的地方之外，地平线上的山、水和城镇。client 从不凭空编一个远景，
所以你自己做的世界在你选定之前没有远景。你从一小组**设定（setting）**里选一个真实的地方围在你的世界周围，
每个设定都是一个已经画好、审过的真实地方。Corner Shop 在海边，所以选 `coast`：圣迭戈湾，和示例小镇一样。

**照着做。** 在 `corner-shop` 所在的文件夹里：

```console
$ mineworld far-field corner-shop --setting coast --into corner-shop-look
wrote [..]/corner-shop-look/2D and [..]/corner-shop-look/3D: the coast setting (San Diego Bay) around world key corner-shop; open the clients with --world-key=corner-shop --far-field=[..]/corner-shop-look/2D (2D) or [..]/corner-shop-look/3D (3D)
  reach      2D 60 m, 3D 100 m from the origin; the source world's extent is in SETTING.md (not checked against the world: judge its extremes in the clients)
```

**你应该看到**它写了两个文件夹，每个 client 一个。每个都是一个小小的 **Presentation Pack**，里面只装着你这个世界的
远景；里面的 `SETTING.md` 写明这是哪个地方。`mineworld far-field --list` 会列出所有设定。

像检查任何 pack 一样检查 2D 那个：

```console
$ mineworld packs validate corner-shop-look/2D
...
corner-shop-look/2D is a valid presentation-pack.
```

### Step 6.3 — 把世界开起来

**照着做。** 启动一个 server。server 是一个一直开着的程序：世界在里面不停地跑，玩家连上它就能加入。
加上 `--town`，没人占着的 seat 就交给那条简单的规则来操控，和 `run` 一样。

<!-- guide: operator-only -->

```console
$ mineworld server corner-shop --town
[mineworld] Corner Shop (corner-shop) — 11 system(s), 3 seat(s)
[world] time scale 1 (by default)
[mineworld] listening on http://127.0.0.1:7878 (ws://127.0.0.1:7878/ws), protocol [..]
[mineworld] 8 entities, 11 system(s), seats: ana, ben, cai
[mineworld] world instance [..]
[mineworld] invite [..] — join with: 127.0.0.1:7878 seat=ana invite=[..]
...
[mineworld] hold 30 s, time scale 1, request budget 10/s burst 20 per seat, 3 seat(s) driven in-server (town: seed 0, cadence 5 wall s)
```

**你应该看到**有一行以 `[mineworld] invite` 开头。`invite` 后面那一长串就是 invite 码，玩家要用它才能加入。
最后一行说的是：在有玩家接手之前，三个 seat 都由规则操控。从现在起，世界里的时间和现实一样快。

server 会一直开着，直到你按 Ctrl+C。先别关它，在同一个文件夹里再开一个终端，做下一步。

不加 `--save` 的话，世界每次都从头开始。想让它两次之间接着跑，就加上 `--save saves/play`，
和[第 04 章](04-three-people.zh-CN.md#step-45--跑一天并且存下来)里一样。

### Step 6.4 — 以 Ben 的身份走一走

2D client 就在[第 01 章](01-get-mineworld.zh-CN.md)下载的 MineWorld 源代码文件夹里。
它要求 `PATH` 上有 [Godot 4.7](https://godotengine.org)。

**照着做。** 还是在第二个终端、同一个文件夹里，以 Ben 的身份加入世界。
把下面的 `INVITE` 换成你的 server 打印出来的那串 invite 码：

<!-- guide: operator-only -->

```sh
"$HOME/MineWorld/mineworld-2d" --server 127.0.0.1:7878 --invite INVITE --seat ben --world-key=corner-shop --far-field=corner-shop-look/2D
```

`--world-key` 说明你加入的是哪个世界，`--far-field` 说明你给它选的远景。这个路径按你所在的文件夹来读。
`$HOME/MineWorld` 是第 01 章放 MineWorld 的地方；放在别处的话就改掉它。

两个 client 的启动器都是 `bash` 脚本。在 Windows 上要用 Git Bash，见 2D client 自己的说明
[`clients/2d/README.md`](../../clients/2d/README.md)；这条路还没有测试过。如果你下载的是现成的程序而不是自己编译
（第 01 章第 1.5 步），那里也有 `mineworld far-field`，但它的启动器暂时还不能把远景交给 client
（[#617](https://github.com/yuema137/MineWorld/issues/617)）。

**你应该看到**一个窗口，斜着从上往下画出 Ben 的家，里面有 Ben、Cai 和一扇门。
现在你就是 Ben 了：你占着他的 seat，规则就不再管他。点一个地方，Ben 就走过去。
穿过门走进小店。点 Ana，看你能对她做什么，比如聊天。点你自己，或者按 Q，看你自己能做什么，比如买面包。

你做的每件事，都是向世界发一个请求。世界说行或不行，client 再把结果画出来。
菜单里变灰的一项，会写明世界为什么会说不行。

**在 3D 里。** 关掉 2D 窗口，然后用 3D client 以同样的方式、在同一个文件夹里以 Ben 的身份加入，用你写好的 3D pack：

<!-- guide: operator-only -->

```sh
"$HOME/MineWorld/mineworld-slice" --server=127.0.0.1:7878 --invite=INVITE --seat=ben --world-key=corner-shop --far-field=corner-shop-look/3D
```

3D client 没有专门为 Corner Shop 画的样子，所以它按世界说的内容把每个地方朴素地画出来：一块地板、每个门口留出缺口的墙，
四周是海岸（[`clients/3d-spike/PRESENTATION.md`](../../clients/3d-spike/PRESENTATION.md) §6）。

## 为什么是这样

玩家、规则、程序，操控一个人的方式都一样：占住一个 seat，然后向世界发请求。
所以第 05 章里 Ben 由规则操控，这一章由你操控，世界本身一个字都不用改。规则在
[`CORE_CONCEPTS.md`](../CORE_CONCEPTS.md#14-controller) 和 [`NETWORKING.md`](../NETWORKING.md)。

下一章：[07 世界的规则](07-rules-of-the-world.zh-CN.md)。

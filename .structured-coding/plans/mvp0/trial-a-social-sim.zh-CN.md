# MVP-0A 社会模拟 — 操作员命令清单

这一页翻译自英文原文 [trial-a-social-sim.md](trial-a-social-sim.md)。两边不一致时，以英文为准。

**说明。** 这是里程碑 MVP-0A（无界面的社会模拟，headless）的试用清单，依据 2026-12-05 的操作员裁定和
[`docs/MVP.md`](../../../docs/MVP.md) §13。它只是测试脚本，不是设计依据：每项检查必须看到什么，由
`docs/MVP.md` §13.3 的验收条目 A-1 … A-9 规定。

**审计。** 下面每条命令都对照 `main` @ `963f0ae5` 编译出的 `mineworld` CLI 核对过（`cargo build -p mineworld-cli`、
`mineworld --help` 和每个子命令的 `--help`）；检查 1–9 在 2026-12-05 于 macOS 上实际跑过，引用的是真实输出。检查 10
只核对了 `--help`、decision 列表和一次 6 秒的 server 启动，没有调用任何模型。这次试用不加任何新工具：全部是现有的
`mineworld` 子命令、现有的 LM controller（`python -m mineworld_cognition`）、现有的 `mineworld-memory` 查看工具，以及
普通 shell（`diff`、`awk`）。实验文件、参数扫描和数据导出属于下一个里程碑（research-use 计划，PR #667）；逐步或逐句的
世界时间不在范围内。

## 0. 准备（一次）

在 `main` 的 checkout 根目录下：

```sh
git fetch origin && git checkout origin/main
cargo build -p mineworld-cli          # 冷编译 10–15 分钟；生成 target/debug/mineworld
MW=target/debug/mineworld
T=../_trial-a                         # 试用文件夹，放在 checkout 外面
mkdir -p $T
```

下面每次运行只要几秒（Market Town 跑 3 个模拟日用了 2.4 秒）。

## 1. 依赖标记

| 标记 | 含义 |
| --- | --- |
| main | 今天已在 `main` 上（审计于 `963f0ae5`，已包含 FE-b #597 和起床时间错开 #656）。 |
| #600 | issue #600 的修复：用 `motivated` controller 的居民会买东西、吃东西。还不是 PR。 |
| #565 | 对话 + 记忆 PR-B（受监管的 cognition、纠正记忆验收）。未合并；按它最近一次报告（2026-11-29），live gate 的 check 2 未达到。 |
| model | 本地模型在运行（Ollama，`qwen3.5:4b`，已准入的默认模型）。不产生任何付费调用。 |

标记不是 `main` 的检查，在对应工作合并前记为 `NOT RUN — waits for <标记>`，既不算通过也不算失败。

## 2. 检查

记录 PASS、FAIL（附上实际打印的内容）或 NOT RUN（附原因）。

输出都写进 `$T` 里的文件，再用 `grep` 或 `head` 看。不要把 `mineworld` 命令直接管道接 `head`：`head` 停止读取后，
`mineworld` 会报 `failed printing to stdout: Broken pipe` 并以 101 退出（已知的 CLI 缺陷，2026-12-05 报告），这不是检查结果。

### 检查 1 — 世界和它的 controller（A-1、A-6）· main

```sh
$MW validate worlds/market-town
$MW decisions worlds/market-town
```

应看到：`Market Town (market-town)`，22 个 system（其中有 `schedule`、`economy`、`employment`、`consumption`、
`sleep`、`needs`），11 个 seat，以及 `worlds/market-town is a valid World Pack.`。decision 列表里每个 seat 都是
`rule; memory: default`。

### 检查 2 — 无界面运行（A-1、A-2、A-3、A-4）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7a | tee $T/s7a.txt
```

不开窗口、不联网、不用模型，应看到：

- 开头一行以 `decisions a2a0e779a366a6e1 (11 rule)` 结尾，然后是 `day 1`、`day 2`、`day 3` 三行；
- `facts sold 47`、`facts items-consumed 29`、`facts portion-used 87`：居民买食物、按份吃掉（FE-b 内容，能量以 kcal
  计：`worlds/market-town/configure/needs.yaml`，每天 2000 kcal）；
- `facts wage-due 7` 和 `facts money-transferred 54`：每笔售卖、每笔工资都是一次资金转移（47 + 7），只有 `economy`
  移动钱；
- `facts fell-asleep 34` 和 `facts woke 26`；
- 一行 `activity`，每个 seat 的 `move` 都大于零；
- `faults 0`。

### 检查 3 — 同一个 seed 得到同一个世界（A-7）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7b > $T/s7b.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7b.txt) && echo SAME
$MW replay worlds/market-town --save $T/s7a
```

应看到：`SAME`（两份报告只在开头行——它写出了存档路径——和耗时上不同），以及
`… 7948 revision(s) re-executed from genesis, 10917 fact(s) and 4 snapshot(s) reproduced byte for byte`。

### 检查 4 — 不同的 seed 得到不同的世界（A-7）· main

```sh
$MW run worlds/market-town --headless --seed 8 --days 3 > $T/s8.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s8.txt) | head
```

应看到：从第一行 `day` 起就有差别，并且 `$T/s8.txt` 结尾是 `faults 0`。

### 检查 5 — 改一个设置：起床时间错开（A-2、A-7）· main

Market Town 让居民在 06:00–09:00 之间陆续起床（它的 `decisions.yaml` 里 `wake_spread_minutes: 180`）。在世界目录之外写一份
操作员 decision 列表把错开关掉，用同一个 seed 再跑：

```sh
cat > $T/no-wake-spread.yaml <<'EOF'
models:
  rule:
    parameters:
      needs: { chance_spend_permille: 0, wake_spread_minutes: 0 }
EOF
$MW run worlds/market-town --headless --seed 7 --days 3 --decisions $T/no-wake-spread.yaml --save $T/s7-nospread > $T/s7-nospread.txt
for s in s7a s7-nospread; do echo "== $s"
  $MW inspect $T/$s --last 100000 | awk '$3=="woke" {t=substr($2,2); s=t%86400;
    printf "day %d %02d:%02d\n", int(t/86400)+1, s/3600, (s%3600)/60}' | sort | uniq -c
done
```

应看到：第二次运行的开头行以 `decisions 3c1981e97904a7ce (11 rule)` 结尾。`== s7a` 下每天早上的起床时间是分散的
（06:00、06:02、07:15、07:18、07:21、07:49、08:01 两次、08:20、08:45）；`== s7-nospread` 下每天早上十个居民在 06:00
一起起床。（两边都有一次 04:45，是有人被别人叫醒，不是闹钟。）`worlds/` 下没有任何文件改动：`git status` 是干净的。

### 检查 6 — 不改世界就换 controller（A-3、A-6）· main；食物结果要等 #600

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --seat-model alice=motivated > $T/alice-motivated.txt
grep -E '^\[mineworld\]|faults' $T/alice-motivated.txt
$MW run worlds/market-town --headless --seed 7 --days 3 \
    --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml > $T/motivated.txt
grep -E '^\[mineworld\]|facts      (sold|items-consumed|wage-due)|faults' $T/motivated.txt
```

应看到：第一个开头行以 `(1 motivated, 10 rule)` 结尾；第二个以 `(11 motivated)` 结尾，有 `wage-due` 行和 `faults 0`。
**现在（main）** 全 motivated 的运行没有 `sold`、也没有 `items-consumed` 行——没人买、没人吃（issue #600）；这一部分
记为 `NOT RUN — waits for #600`。**#600 合并后** 这两行都出现且大于零。

### 检查 7 — 查看事实/事件日志（A-8）· main

```sh
$MW inspect $T/s7a --last 10
$MW biography worlds/market-town --save $T/s7a --person alice > $T/alice-biography.txt
head -20 $T/alice-biography.txt
$MW perceived worlds/market-town --save $T/s7a --person bob > $T/bob.txt
grep -E ' (sold|money-transferred|spoke) ' $T/bob.txt | head
$MW perceived worlds/market-town --save $T/s7a --person bob --json > $T/bob.jsonl
grep -oE '"utterance":"(I remember|Earlier)[^}]*' $T/bob.jsonl | head -3
```

应看到：`inspect` 写出世界实例、每个 system 及其版本、最新 revision 和时间、每种 fact 的数量、最新十条 fact 及各自的起因，
以及一行 `AC-9 every cause resolves: 10917 fact(s) checked`。`biography` 按时间列出 Alice 的经历，带人名
（`with grace "Grace Liu"`）。`perceived` 按 fact 编号和世界秒列出 Bob 感知到的事：他在商店的购买（`sold`，每条后面跟着
它的 `money-transferred`）和身边人说的话。给 `perceived` 加 `--json` 可以看每条 fact 的完整内容（比如一笔售卖的 `price`，
单位是分）。最后一条命令显示规则 controller 的对话记忆（A-5，`docs/MVP.md` §9.2）：以 `I remember you. You said "…"`
开头、接着 `Earlier, Erin Walsh said "…" to me.` 的回复，来自感知日志。已知的内容问题，不算这项检查失败：两个规则居民之间
的这种回复会引用之前的回复，所以引用会层层嵌套（`I remember you. You said "I remember you. …`）。

### 检查 8 — 停下再继续（A-9）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 5 --save $T/s7a | grep -E '^\[mineworld\]|^history'
$MW run worlds/market-town --headless --seed 7 --days 5 | grep '^history'
$MW replay worlds/market-town --save $T/s7a
```

应看到：第一个开头行写着 `resumed …/s7a/world.sqlite at revision 7948`；两行 `history` 都是
`17924 facts, fingerprint dbb0443cbf221393`（先跑三天再跑两天，等于一次跑五天）；`replay` 逐字节重现 13224 个 revision。
用 Ctrl-C 中断一次 `run` 再重跑同一条命令，得到的是同一个世界。

### 检查 9 — 有模型 seat 但没有模型（A-6）· main

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml
$MW run worlds/market-town --headless --seed 7 --days 1 \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml > $T/alice-lm-run.txt
grep -E '^\[mineworld\]|faults' $T/alice-lm-run.txt
```

应看到：列表里是 `alice lm → rule (run hosts no out-of-process model)`，运行开头行以
`(11 rule); alice: lm → rule (run hosts no out-of-process model)` 结尾，运行正常结束，Alice 由她的后备 `rule` 驱动。
世界从不需要模型。（这个示例列表替换了 Market Town 自己的 `decisions.yaml`，所以它的运行没有起床错开；这是列表的选择，
不是故障。）

### 检查 10 — 会记事的 LM seat（A-5、A-6）· main（命令）；#565（记忆行为的验收）；model

在 checkout 根目录开两个终端，最后再用第三个终端查看。终端 1，无界面的世界，Alice 用语言模型，其他人用规则：

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $T/lm
```

终端 2，LM controller（配置里的相对路径以复制后的文件所在目录为准）：

```sh
cp cognition/lm-controller/examples/local.toml $T/local.toml
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $T/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $T/local.toml
```

让它跑大约十分钟（Market Town 的时间倍率是 12，约两个模拟小时），让居民在咖啡馆和 Alice 说话。先在终端 2 按 Ctrl-C，
再在终端 1 按 Ctrl-C。然后：

```sh
$MW inspect $T/lm --last 3 | grep -E '^world|^head'      # 世界实例 id，以及 t<秒> 形式的最新时间
uv run mineworld-memory inspect $T/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace
```

`<instance>` 是 server 打印的世界实例（也就是 `$T/cognition-state/` 下唯一的文件夹）；`<seconds>` 是去掉 `t` 的最新时间。

应看到：终端 1 打印 `world instance <instance>` 和
`alice: lm → rule (in-server until the model's process takes the seat over)`；终端 2 接管 Alice 的 seat。recall 列出 Alice
记得的内容，`--trace` 为每一行写出它依据的 fact 编号；每个编号都出现在
`$MW perceived worlds/market-town --save $T/lm --person alice` 里，所以 Alice 只记得她感知到的事。用同样的命令重新启动两个
终端：世界从存档继续，同样的 recall 仍然保留她之前知道的内容。停掉模型（或者根本不启动），Alice 继续按 `rule` 生活。

这些命令 `main` 上都有。Alice 的回复是否真正用上她记得的内容，是 #565 的验收（它的纠正记忆场景和 live gate）；#565 合并前，
这一部分记为 `NOT RUN — waits for #565`。

## 3. 要回报什么

每项检查：编号、PASS / FAIL / NOT RUN，每个 FAIL 附上实际打印的内容。并写上编译二进制所用的 commit
（`git rev-parse --short HEAD`）。

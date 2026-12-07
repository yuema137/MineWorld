# MVP-0A 社会模拟 — 操作员命令清单

这一页翻译自英文原文 [trial-a-social-sim.md](trial-a-social-sim.md)。两边不一致时，以英文为准。

**说明。** 这是里程碑 MVP-0A（无界面的社会模拟，headless）的试用清单，依据 2026-12-05 的操作员裁定和
[`docs/MVP.md`](../../../docs/MVP.md) §13。它只是测试脚本，不是设计依据：每项检查必须看到什么，由
`docs/MVP.md` §13.3 的验收条目 A-1 … A-9 规定。

**审计。** 2026-12-06 在 macOS 上，用 `main` @ `68a312f05`（#565、#675、#677 之后）编译的 `mineworld` CLI，把下面每项
检查都按原文跑过，引用的输出就是那次运行的结果。第 10 项在你要求的两个模型上都跑了（2026-12-06 裁定，
“本地qwen和luna 5.6都得跑通”）：通过 Ollama 的固定本地模型 `qwen3.5:9b-q4_K_M-mwgate`，以及 OpenAI `gpt-5.6-luna`。
第一次审计在 `963f0ae5`（2026-12-05），跑了第 1–9 项，第 10 项只启动了 server。#714 审查之后，新增和改动的条件在
`68a312f05` 上重跑过。第 1–9 项按现在的写法在新存档上重跑。第 10 项的新命令（引用编号计数、recall 比较和花费合计）是在两个
模型会话保留下来的文件上跑的，没有重新开模型会话。在那次 luna 运行里，第一次会话的调用记录挪到了 `spend-log/`，而不是 `calls/`。这次试用不加任何新工具：全部是现有的
`mineworld` 子命令、现有的 LM controller（`python -m mineworld_cognition`）、现有的 `mineworld-memory` 查看工具，以及
普通 shell（`diff`、`awk`）。实验文件、参数扫描和数据导出属于下一个里程碑（research-use 计划，PR #667）；逐步或逐句的
世界时间不在范围内。

## 0. 准备（一次）

在 `main` 的 checkout 根目录下：

```sh
git fetch origin && git checkout origin/main
cargo build -p mineworld-cli          # 2026-12-06 从空的 target 编译用了 2.5 分钟；机器忙时最多 15 分钟
MW=target/debug/mineworld
T=../_trial-a                         # 试用文件夹，放在 checkout 外面
mkdir -p $T
```

第 1–9 项每次运行只要几秒：它们的全部命令加起来跑了 18 秒。第 10 项每个模型跑 15 分钟。算上阅读，编译之后整份清单
大约 75 分钟。

**检查按关系判定，不按绝对数值。** 每项检查的通过条件都写成一个不随内容变化的关系：同一个 seed 重印同样的报告；
`replay` 逐字节重现存档；每次资金转移都是一笔售卖、一笔已付的工资或扣款；设置打开时起床时间分散，关掉时一起起床。
“`<commit>` 的例子”下面引用的计数、摘要和指纹是那个版本打印的结果，只是标明出处的例子，不是通过条件，因为内容和规则的
改动会改变它们，比如动作时长的工作（#669：AD-a 的吃饭 `Process`、AD-b 的对话 `Process`）。

**MVP-0A 的验收不等动作时长。** #669、AD-a、AD-b 不是任何一项检查的依赖。它们如果先合并，每项检查照样按文中成立，只有
例子里的数值会变。

## 1. 依赖标记

| 标记 | 含义 |
| --- | --- |
| main | 在 `main` 上（审计于 `68a312f05`）。包含 FE-b #597、起床时间错开 #656、对话 + 记忆 #565、管道断开时安静退出 #675，以及 motivated 居民吃东西的修复 #677（issue #600）。 |
| qwen | Ollama 运行 #565 gate 固定用的本地模型 `qwen3.5:9b-q4_K_M-mwgate`（先 `ollama pull qwen3.5:9b-q4_K_M`，再 `ollama create qwen3.5:9b-q4_K_M-mwgate -f cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile`）。不产生付费调用。 |
| luna | `~/.config/mineworld/secrets.env` 里有 OpenAI API key（`OPENAI_API_KEY=…`）。付费：2026-12-06 第 10 项的 15 分钟花了 US$0.0236（§2，检查 10）。 |

如果某项检查在 `main` 之外的标记做不到（qwen 没有 Ollama 或没有固定标签，luna 没有 key），把那一半记为
`NOT RUN — <原因>`，既不算通过也不算失败，也不要换别的模型代替。

## 2. 检查

记录 PASS、FAIL（附上实际打印的内容）或 NOT RUN（附原因）。

输出都写进 `$T` 里的文件，再用 `grep` 或 `head` 看。从 #675 起，把 `mineworld` 命令管道接 `head` 也会在 `head` 停止读取时
安静结束（退出码 141，和常见命令行工具一样）；在那之前它会打印 `failed printing to stdout: Broken pipe` 并以 101 退出
（issue #672）。

### 检查 1 — 世界和它的 controller（A-1、A-6）· main

```sh
$MW validate worlds/market-town
$MW decisions worlds/market-town
```

应看到：`Market Town (market-town)`，它的 system（其中有 `schedule`、`economy`、`employment`、`consumption`、
`sleep`、`needs`；`68a312f05` 时共 22 个），它的 seat（11 个），以及 `worlds/market-town is a valid World Pack.`。
decision 列表里每个 seat 都是 `rule; memory: default`。

### 检查 2 — 无界面运行（A-1、A-2、A-3、A-4）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7a | tee $T/s7a.txt
$MW inspect $T/s7a --last 100000 | awk '$3=="fell-asleep" {t=substr($2,2); s=t%86400;
  printf "%02d:%02d\n", s/3600, (s%3600)/60}' | sort | uniq -c
$MW validate worlds/market-town > $T/validate.txt
for p in alice bob carol dev erin felix grace hana ivan visitor wanderer; do
  id=$(awk -v k=$p '$2==k {print $1}' $T/validate.txt)
  $MW perceived worlds/market-town --save $T/s7a --person $p --json > $T/$p.jsonl
  went=$(grep "\"event_type\":\"person-entered-place\",\"subjects\":\[\"$id\"\]" $T/$p.jsonl |
    grep -o '"place":{"entity":"[0-9]*"' | grep -o '[0-9]*' | sort -u |
    while read n; do awk -v n=$n '$1==n {print $2}' $T/validate.txt; done | sort -u | tr '\n' ' ')
  for place in $(grep -o '{ from: "[0-9:]*", place: [a-z-]*' worlds/market-town/people/$p.yaml | awk '{print $NF}' | sort -u); do
    case " $went" in *" $place "*) echo "$p reached $place";; *) echo "$p NEVER reached $place";; esac
  done
done
```

第二条命令按时钟时间列出居民入睡的时刻（`fell-asleep` fact）。循环从每个 seat 的人物文件里取出它 `routine:` 中的地点，
和这个居民在存档里进入过的地点（它自己的 `person-entered-place` fact）对照。只用 `mineworld` 的输出、`grep` 和 `awk`。

不开窗口、不联网、不用模型，通过条件：

- 开头一行以 `(11 rule)` 结尾，每个模拟日一行 `day`（`day 1` … `day 3`）；
- `facts sold`、`facts items-consumed`、`facts portion-used` 都出现且大于零：居民买食物、按份吃掉（FE-b 内容，能量以 kcal
  计：`worlds/market-town/configure/needs.yaml`，每天 2000 kcal）；
- `facts wage-due` 出现且大于零，钱只以售卖和已付工资的方式移动：`money-transferred` = `sold` +（`wage-due` −
  `wage-unpaid`）+（`wage-deduction-due` − `deduction-unpaid`），没有的行按 0 算；
- `facts fell-asleep` 和 `facts woke` 都出现，并且每个 `fell-asleep` 时刻都在夜里，20:00 到 06:00 之间；
- 循环为每个 seat（11 个）都打印了行，并且没有 `NEVER`：三天里每个居民都进入过它的日程里写的每个地点；
- `activity` 行里每个 seat 的 `move` 都大于零；
- `faults 0`。

`68a312f05` 的例子（和 `963f0ae5` 相同）：开头 `decisions a2a0e779a366a6e1 (11 rule)`；`sold 47`、`items-consumed 29`、
`portion-used 87`、`wage-due 7`、`money-transferred 54`（= 47 + 7，没有未付工资，没有扣款）、`fell-asleep 34`、`woke 26`。入睡时刻：20:30 到
00:30（20:30 一次，大多数夜里在 21:15–23:45，00:00 和 00:30 各两次）。循环为 11 个 seat 打印了 37 行 `reached`，没有 `NEVER`。

**这项检查没有说明的：** 能量以千卡计（A-3）不出现在任何打印出来的 fact 里。`portion-used` 带的是剩下的份数，不是千卡；
千卡数（`nourishment-assigned`）是内部 fact，`perceived` 不显示。千卡内容就是配置（`worlds/market-town/configure/needs.yaml`、
每个物品文件的 `energy_kcal`），由 FE-b #597 的测试验证。

### 检查 3 — 同一个 seed 得到同一个世界（A-7）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7b > $T/s7b.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7b.txt) && echo SAME
$MW replay worlds/market-town --save $T/s7a
```

通过条件：两份报告都有 `history` 行（`grep -c '^history' $T/s7a.txt $T/s7b.txt` 对每个文件都打印 1），`diff` 什么都不打印并接着
打印 `SAME`（两份报告只能在开头行——它写出了存档路径——和耗时上不同），并且 `replay` 以 `… reproduced byte for byte` 结尾，
它的 fact 数等于 `$T/s7a.txt` 里 `history` 行的数。

`68a312f05` 的例子：`7948 revision(s) re-executed from genesis, 10917 fact(s) and 4 snapshot(s) reproduced byte for byte`。

### 检查 4 — 不同的 seed 得到不同的世界（A-7）· main

```sh
$MW run worlds/market-town --headless --seed 8 --days 3 > $T/s8.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s8.txt) | head
```

通过条件：`diff` 打印出差别，并且 `$T/s8.txt` 结尾是 `faults 0`。（`68a312f05` 的例子：从第一行 `day` 起就不同。）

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

通过条件：第二次运行的 decision 摘要和第一次不同；`== s7a` 下每天早上闹钟叫醒的时间落在 06:00 到 09:00 之间的好几个不同
时刻；`== s7-nospread` 下所有闹钟叫醒都在 06:00；`git status` 显示 `worlds/` 下没有改动。两边都出现的、在 06:00–09:00 之外的
起床，是有人被别人叫醒（原因 `asked`），不是闹钟，不计入。

`68a312f05` 的例子：摘要 `a2a0e779a366a6e1` 和 `3c1981e97904a7ce`；有错开时每天早上是 06:00、06:02、07:15、07:18、07:21、
07:49、08:01 两次、08:20、08:45；没有错开时十个居民都在 06:00；两边都有一个居民在 04:45 被叫醒。

### 检查 6 — 不改世界就换 controller（A-3、A-6）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --seat-model alice=motivated > $T/alice-motivated.txt
grep -E '^\[mineworld\]|faults' $T/alice-motivated.txt
$MW run worlds/market-town --headless --seed 7 --days 3 \
    --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml > $T/motivated.txt
grep -E '^\[mineworld\]|facts      (sold|items-consumed|wage-due)|faults' $T/motivated.txt
```

通过条件：第一个开头行以 `(1 motivated, 10 rule)` 结尾，运行以 `faults 0` 结束；第二个开头行以 `(11 motivated)` 结尾，
运行中 `facts sold`、`facts items-consumed`、`facts wage-due` 都大于零，并且 `faults 0`：用 `motivated` controller 的居民
会买、会吃（#677，issue #600），`worlds/` 下没有文件改动。

`68a312f05` 的例子：摘要 `4b2a7abf9c9370a3` 和 `bb32b13cc342dc27`；全 motivated：`sold 123`、`items-consumed 114`、
`wage-due 7`、`money-transferred 130`（= 123 + 7）。在 `963f0ae5`（#677 之前），全 motivated 的运行没有 `sold`、也没有
`items-consumed` 行。已知未决发现 F-600-1（#677）：日程从不经过咖啡馆的居民仍然不吃东西；它等你决定，不改变这项检查的
关系。

### 检查 7 — 查看事实/事件日志（A-8）· main

```sh
$MW inspect $T/s7a --last 10
$MW biography worlds/market-town --save $T/s7a --person alice > $T/alice-biography.txt
head -20 $T/alice-biography.txt
$MW perceived worlds/market-town --save $T/s7a --person bob > $T/bob.txt
grep -E ' (sold|money-transferred|spoke) ' $T/bob.txt | head
$MW perceived worlds/market-town --save $T/s7a --person bob --json > $T/bob.jsonl
grep -oE '"utterance":"(I remember|Earlier)[^}]*' $T/bob.jsonl | head -3
grep -cE '"utterance":"(I remember|Earlier)' $T/bob.jsonl
```

通过条件：`inspect` 打印 `AC-9 every cause resolves: N fact(s) checked`，N 等于 `$T/s7a.txt` 里 `history` 行的 fact 数；最后一条
命令打印的数至少是 1：Bob 至少感知到一条回忆起之前对话的规则回复。这是 A-5 的规则那一半。`68a312f05` 的例子：N = 10917
（history 10917），这样的话有 86 条。

还应看到：`inspect` 写出世界实例、每个 system 及其版本、最新 revision 和时间、每种 fact 的数量、最新十条 fact 及各自的起因，
以及一行 `AC-9 every cause resolves: N fact(s) checked`，N 是存档的 fact 数（`68a312f05` 时为 10917）。`biography` 按时间
列出 Alice 的经历，带人名（`with grace "Grace Liu"`）。`perceived` 按 fact 编号和世界秒列出 Bob 感知到的事：他在商店的
购买（`sold`，每条后面跟着它的 `money-transferred`）和身边人说的话。给 `perceived` 加 `--json` 可以看每条 fact 的完整内容
（比如一笔售卖的 `price`，单位是分）。最后一条命令显示规则 controller 的对话记忆（A-5，`docs/MVP.md` §9.2）：以
`I remember you. You said "…"` 开头、接着 `Earlier, Erin Walsh said "…" to me.` 的回复，来自感知日志。已知的内容问题，
不算这项检查失败：两个规则居民之间的这种回复会引用之前的回复，所以引用会层层嵌套（`I remember you. You said "I remember you. …`）。

### 检查 8 — 停下再继续（A-9）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 5 --save $T/s7a | grep -E '^\[mineworld\]|^history'
$MW run worlds/market-town --headless --seed 7 --days 5 | grep '^history'
$MW replay worlds/market-town --save $T/s7a
```

通过条件：第一个开头行写着 `resumed …/s7a/world.sqlite at revision …`；两条命令都打印了 `history` 行，并且两行完全相同（先跑三天再跑两天，等于
一次跑五天）；`replay` 以 `reproduced byte for byte` 结尾。

`68a312f05` 的例子：从 revision 7948 继续；两行 `history` 都是 `17924 facts, fingerprint dbb0443cbf221393`；`replay` 重现
13224 个 revision。用 Ctrl-C 中断一次 `run` 再重跑同一条命令，得到的是同一个世界。

### 检查 9 — 有模型 seat 但没有模型（A-6）· main

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml
$MW run worlds/market-town --headless --seed 7 --days 1 \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml > $T/alice-lm-run.txt
grep -E '^\[mineworld\]|faults' $T/alice-lm-run.txt
```

应看到：列表里是 `alice lm → rule (run hosts no out-of-process model unless run --cognition hosts it in lockstep)`（列表提到 `run --cognition`，ARC-383），运行开头行以
`(11 rule); alice: lm → rule (run hosts no out-of-process model)` 结尾，运行正常结束，Alice 由她的后备 `rule` 驱动。
世界从不需要模型。（这个示例列表替换了 Market Town 自己的 `decisions.yaml`，所以它的运行没有起床错开；这是列表的选择，
不是故障。）

### 检查 10 — 会记事的 LM seat（A-5、A-6）· main；qwen；luna

这项检查每个模型跑一次：通过 Ollama 的固定本地模型（`qwen`），以及 OpenAI `gpt-5.6-luna`（`luna`）。你在 2026-12-06 裁定两个
都必须通过。每个模型用自己的文件夹，让它的世界和记忆互不相干：

```sh
TQ=$T/qwen; TL=$T/luna; mkdir -p $TQ $TL
```

**每个模型的配置**都是复制 `cognition/lm-controller/examples/local.toml` 后做下面的改动。

**qwen**（`$TQ/local.toml`）。复制示例，只改 `[backends.local]` 下的 `model`，改成 `model = "qwen3.5:9b-q4_K_M-mwgate"`。
从 #716 起，示例本身就设了 `structured_output = "json_schema"`（#565 的 live gate 9 对这个模型用的设置），以及每小时
120 次调用、每天 2 000 000 个 token 的 `[budgets]` 表。只有 `structured_output` 和 gate 9 一致；gate 9 的预算和 controller 设置
不同（每小时 7 次调用、`max_calls = 1`、`feeling = false`），所以这不是 gate 9 的配置。这个 `[budgets]` 表对这项检查够用：默认值（20 次调用、30 000 个 token）大约七次决策后
就会让 seat 停下。没有 `ledger` 时，预算的计数存在内存里，每次会话重新开始，对不花钱的模型没有坏处。

**luna**（`$TL/local.toml`），和 2026-12-06 实际运行的完全一样：
- 在 `[recording]` 下设 `mode = "record"` 并加 `cassette = "calls.jsonl"`，这样每次调用和它的 token 用量都有记录；
- 在 `[tiers]` 下设 `social = "luna"`；
- 把 `[backends.local]` 换成这一段：

```toml
[backends.luna]
preset    = "openai"                 # key_env = OPENAI_API_KEY, read from the environment only
model     = "gpt-5.6-luna"
reasoning = "off"

[budgets]
ledger              = "cognition-state/budget.sqlite"   # kept across sessions, so the per-seat ceilings span both
calls_per_wall_hour = 120
tokens_per_wall_day = 2000000
max_in_flight       = 2                                 # the default, stated as run
call_timeout_s      = 20                                # the default, stated as run
```

这里不用按世界日计的预算（MA-3a，PR #691）：`calls_per_world_day` 和 `tokens_per_world_day` 只有写在 `[budgets]` 下才生效。
MA-3a 之前的版本写下的 `ledger` 不做迁移：第一次启动时它被改名为 `cognition-state/budget.sqlite.schema1`，由一个新的 ledger
取代，终端 2 会打印一行 `[cognition] budgets.ledger:` 说明此事。两次 luna 会话要用同一个版本运行，这样上限才能跨越两次会话。

**依次跑每个模型**（`X` 是 `$TQ` 或 `$TL`）。在 checkout 根目录开两个终端，最后再用第三个终端查看。终端 1 运行无界面的世界，
Alice 用语言模型，其他人用规则：

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $X/lm
```

终端 2 运行 LM controller。配置里的相对路径以文件所在目录为准。

luna 要先把 key 放进这个 shell，而且只放这一个：只导出 `OPENAI_API_KEY`，从不打印。已经设好 `OPENAI_API_KEY` 的任何 shell
也可以。`~/.config/mineworld/secrets.env` 是你自己的本地文件，不是 MineWorld 运行时需要的东西。

```sh
. ~/.config/mineworld/secrets.env; export OPENAI_API_KEY; test -n "$OPENAI_API_KEY" && echo "key set"
```

然后，两个模型都运行下面的命令。如果 7878 端口已被占用，给终端 1 加 `--listen 127.0.0.1:<port>`，并在 `local.toml` 里把
`server = "ws://127.0.0.1:<port>/ws"` 设成一致。

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $X/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $X/local.toml
```

让它跑十分钟：Market Town 的时间倍率是 12，约两个模拟小时，够居民在咖啡馆和 Alice 说话。先在终端 2 按 Ctrl-C，再在终端 1
按 Ctrl-C。**记下终端 2 的最后一行**（`alice: consults N, acted M, invalid_answers …, fallbacks …, budget_refusals …`）。如果某个 `[budgets]` 上限让 seat 停下，
终端 2 会打印下面这样的行，每个上限、每个时间窗只打印一次：`[cognition] alice: budget reached: tokens_per_wall_day <spent> of
<ceiling> tokens used in the rolling 24 h (this call asked <n> more); no model call until the window frees. Raise
[budgets] tokens_per_wall_day in the cognition configuration.` 调用次数上限的那一行写的是 `calls_per_wall_hour` 和 rolling hour。
`budget_refusals` 统计这些决策，Alice 在这些决策上退回 `rule`。然后：

```sh
$MW inspect $X/lm --last 3 | grep -E '^world|^head'      # 世界实例 id，以及 t<秒> 形式的最新时间
uv run mineworld-memory inspect $X/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace > $X/recall-1.txt
$MW perceived worlds/market-town --save $X/lm --person alice > $X/alice-perceived.txt
grep -oE '^ +[0-9]+: held' $X/recall-1.txt | grep -oE '[0-9]+' | sort -u > $X/cited.txt
awk '{print $1}' $X/alice-perceived.txt | sort -u > $X/perceived-ids.txt
echo "cited $(wc -l < $X/cited.txt)  not perceived $(comm -23 $X/cited.txt $X/perceived-ids.txt | wc -l)"
$MW perceived worlds/market-town --save $X/lm --person alice --json > $X/alice.jsonl
grep '"speaker":{"entity":"10"' $X/alice.jsonl | grep -oE '"utterance":"[^}]*' | tail -8
```

- `<instance>` 是 server 打印的世界实例：`$X/cognition-state/` 下唯一的那个文件夹。
- `<seconds>` 是去掉 `t` 的最新时间。
- 实体 10 是 Alice。

**只对 luna，第二次会话前：** 把第一次会话的调用记录挪开。正常停止会留下 `calls.jsonl`，下一次会话会把它覆盖。中断停止会留下
`calls.jsonl.partial`，它会让下一次会话无法记录。

```sh
mkdir -p $TL/calls; mv $TL/calls.jsonl $TL/calls/session-1.jsonl; [ -f $TL/calls.jsonl.partial ] && mv $TL/calls.jsonl.partial $TL/calls/session-1-interrupted.jsonl
```

用同样两条命令重新启动终端 1 和 2；不要再复制 `local.toml`。跑五分钟，像前面一样停下两边，再记下终端 2 的最后一行。然后在新的
最新时间用同样的方法写出 `recall-2.txt`，比较两次的 recall：

```sh
for f in recall-1 recall-2; do grep -E '^[A-Z][a-z]+ [A-Z][a-z]+: met' $X/$f.txt |
  awk -F': ' '{n=split($2,a,", "); sub(/ exchanges.*/,"",a[n]); print $1 ":" a[n]}' | sort > $X/$f.people; done
join -t: -a1 -e MISSING -o 0,1.2,2.2 $X/recall-1.people $X/recall-2.people |
  awk -F: '$3=="MISSING" || $3+0 < $2+0 {bad++; print "LOST " $0} END {print NR " people in recall-1, " bad+0 " lost or with fewer exchanges"}'
```

**luna 的花费：** 把两次会话记录里的 token 用量加起来，按每百万输入 token US$0.20、每百万输出 token US$1.20 计算（OpenAI 对
`gpt-5.6-luna` 的价格，2026-11-29 查阅）：

```sh
cat $TL/calls/*.jsonl $TL/calls.jsonl | grep -o '"input_tokens": [0-9]*\|"output_tokens": [0-9]*' |
  awk -F': ' '/input/ {i+=$2; n++} /output/ {o+=$2} END {printf "calls %d  input %d  output %d  US$%.4f\n", n, i, o, i*0.20/1e6 + o*1.20/1e6}'
```

**每个模型都要满足下面全部条件才算通过：**
- 两次会话里，终端 1 都打印了 `alice: lm → rule (in-server until the model's process takes the seat over)`；
- **两次**会话最后一行的 `acted` 都大于零，说明重启前后都是模型在驱动 Alice；
- `cited … not perceived …` 一行显示至少引用了一个编号，并且 `not perceived 0`，说明 trace 引用的每条 fact 都是 Alice 感知过的；
- 重启后终端 1 打印了 `resumed …`；
- 比较结果至少有一个人，并打印 `0 lost or with fewer exchanges`：重启前 Alice 认识的每个人，重启后仍被回忆起，交流次数不少于之前。

`acted` 没有最低数值，因为 `docs/MVP.md` 没有定义。但两次会话的 consults、acted、invalid_answers、fallbacks 都要记下来（§3），
这样大部分回答无效的运行也看得出来。

**怎么看这些计数。**
- **`acted` > 0 仍然是通过条件。**
- **`invalid_answers` 统计的是失败的尝试，不是决策次数。** 每一次回答无效的尝试记一次，而一次决策可能重试，所以它可能比
  `consults` 还大（qwen 例子的第 1 次会话：10 次决策里 11 次）。
- **健康的会话在大多数决策上都会行动，** 无效回答和超时比决策次数少得多，就像 luna 的例子和 qwen 的第 2 次会话那样。
- **如果无效回答或超时比 `acted` 还多，** 像 qwen 的第 1 次会话那样（acted 4，超时 6 次），多半是机器负载高。看一下 `uptime`，
  在空闲的机器上重跑，并把负载和结果一起报告。

**这项检查没有说明什么。**
- A-5 还要求记忆库里*只*有 Alice 感知过的东西。这项检查只对 trace 引用的编号验证了这一点。记忆库的其余部分依靠 #565 自己的验收：
  它的纠正记忆场景。
- Alice 的回复是否真正用上她记得的内容，也是 #565 的验收：那个场景，加上它在固定 qwen 模型上的 live gate 9。
  同一个 gate 在 luna 上（2026-12-06）只在 (e) 上失败（`pr-playable-dialogue-memory.md` §11.28）。按两个模型都要通过的
  规定，luna 上的这一半在某个修复在两个模型上都通过 gate 之前保持未完成；候选是 B2 设计
  （`pr-dialogue-b2-fact-recalls.md`，2026-12-06 冻结，尚未实现）。

停掉模型（或者根本不启动），Alice 继续按 `rule` 生活，检查 9 已经说明了这一点。

例子（2026-12-06）。qwen 在 `d69d8b815`（#716 已合并）上运行，复制了示例、只改了 `model`。luna 在 `68a312f05` 上运行。

| | qwen `qwen3.5:9b-q4_K_M-mwgate`，`d69d8b815` | luna `gpt-5.6-luna`，`68a312f05` |
| --- | --- | --- |
| 第 1 次，10 分钟 | consults 10，acted 4，无效回答 11，后备 6，budget_refusals 0（超时 6 次、breaker 触发 1 次，机器负载高） | consults 39，acted 37，无效回答 1，后备 0 |
| 第 2 次，5 分钟 | consults 9，acted 8，无效回答 1，后备 1，budget_refusals 0 | consults 11，acted 10，无效回答 0，后备 0 |
| `cited … not perceived …` | `cited 34  not perceived 0` | `cited 34  not perceived 0` |
| 比较结果 | `11 people in recall-1, 0 lost or with fewer exchanges`；Bob 10 → 23，Grace 29 → 38 | `11 people in recall-1, 0 lost or with fewer exchanges`；Bob 31 → 50，Grace 39 → 55 |
| Alice 说的话（例子） | "Not for long. Just got started."；"That was a long time ago." | "I remember. You asked if I'd been here long, and I said I was meant to start at five-thirty." |
| 花费 | US$0 | `calls 51  input 92718  output 4204  US$0.0236` |

#716 之前，示例里是 `structured_output = "none"`，也没有 `[budgets]` 表。在 `68a312f05` 上复制它、只改 `model` 的那次运行失败了：
- 14 次决策里，Alice 通过模型行动 0 次，无效回答 14 次（`not_offered`、`unknown_person`、超时）；
- 大约七次决策之后，默认的 token 预算拒绝了之后的所有调用。

### Check 11 — 无界面运行中的模型座位（A-5、A-7）· main；qwen

`mineworld run --cognition` 以锁步方式托管 Alice 的 `lm` 座位（`ARC-383`）：世界等待每一次决策，所以用本地模型跑一个模拟日，
耗时取决于决策本身。使用 Check 10 的 qwen 配置（`$TQ/local.toml`），去掉 `server` 那一行，并用一个新的文件夹：

```sh
TH=$T/headless; mkdir -p $TH
grep -v '^server' $TQ/local.toml > $TH/local.toml
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $TH/seats.json
# 在 $TH/local.toml 中设置 decisions_json = "seats.json" 和 store = "cognition-state"
$MW run worlds/market-town --headless --seed 7 --days 1 --save $TH/save \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml \
    --cognition -- .venv/bin/python -m mineworld_cognition --lockstep --config $TH/local.toml > $TH/run.txt
grep -E '^\[mineworld\]|^lockstep|faults|talk' $TH/run.txt
$MW replay worlds/market-town --save $TH/save
```

应看到：运行开头行以 `alice: lm (lockstep cognition)` 结尾，有一行 `lockstep   2880 steps, …`，至少一行
`requests   talk accepted`，`faults     0`，并且在没有任何 cognition 进程的情况下 replay 通过。如果模型连续失败三次，运行会停止并说明原因；
再次运行同一命令即可从存档继续。

## 3. 要回报什么

每项检查：编号、PASS / FAIL / NOT RUN，每个 FAIL 附上实际打印的内容。检查 10 还要写上每个模型、每次会话终端 2 的
`consults`、`acted`、`invalid_answers`、`fallbacks`，以及 luna 的花费行。并写上编译二进制所用的 commit（`git rev-parse --short HEAD`）。

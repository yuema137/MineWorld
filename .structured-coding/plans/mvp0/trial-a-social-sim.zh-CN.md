# MVP-0A 社会模拟 — 操作员命令清单

这一页翻译自英文原文 [trial-a-social-sim.md](trial-a-social-sim.md)。两边不一致时，以英文为准。

**说明。** 这是里程碑 MVP-0A（无界面的社会模拟，headless）的试用清单，依据 2026-12-05 的操作员裁定和
[`docs/MVP.md`](../../../docs/MVP.md) §13。它只是测试脚本，不是设计依据：每项检查必须看到什么，由
`docs/MVP.md` §13.3 的验收条目 A-1 … A-9 规定。

**审计。** 2026-12-06 在 macOS 上，用 `main` @ `68a312f05`（#565、#675、#677 之后）编译的 `mineworld` CLI，把下面每项
检查都按原文跑过，引用的输出就是那次运行的结果。第 10 项在你要求的两个模型上都跑了（2026-12-06 裁定，
“本地qwen和luna 5.6都得跑通”）：通过 Ollama 的固定本地模型 `qwen3.5:9b-q4_K_M-mwgate`，以及 OpenAI `gpt-5.6-luna`。
第一次审计在 `963f0ae5`（2026-12-05），跑了第 1–9 项，第 10 项只启动了 server。这次试用不加任何新工具：全部是现有的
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
```

不开窗口、不联网、不用模型，通过条件：

- 开头一行以 `(11 rule)` 结尾，每个模拟日一行 `day`（`day 1` … `day 3`）；
- `facts sold`、`facts items-consumed`、`facts portion-used` 都出现且大于零：居民买食物、按份吃掉（FE-b 内容，能量以 kcal
  计：`worlds/market-town/configure/needs.yaml`，每天 2000 kcal）；
- `facts wage-due` 出现且大于零，钱只以售卖和已付工资的方式移动：`money-transferred` = `sold` +（`wage-due` −
  `wage-unpaid`）+（`wage-deduction-due` − `deduction-unpaid`），没有的行按 0 算；
- `facts fell-asleep` 和 `facts woke` 都出现；
- `activity` 行里每个 seat 的 `move` 都大于零；
- `faults 0`。

`68a312f05` 的例子（和 `963f0ae5` 相同）：开头 `decisions a2a0e779a366a6e1 (11 rule)`；`sold 47`、`items-consumed 29`、
`portion-used 87`、`wage-due 7`、`money-transferred 54`（= 47 + 7，没有未付工资，没有扣款）、`fell-asleep 34`、`woke 26`。

### 检查 3 — 同一个 seed 得到同一个世界（A-7）· main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7b > $T/s7b.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7b.txt) && echo SAME
$MW replay worlds/market-town --save $T/s7a
```

通过条件：`diff` 什么都不打印并接着打印 `SAME`（两份报告只能在开头行——它写出了存档路径——和耗时上不同），并且
`replay` 以 `… reproduced byte for byte` 结尾，它的 fact 数等于 `$T/s7a.txt` 里 `history` 行的数。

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
```

应看到：`inspect` 写出世界实例、每个 system 及其版本、最新 revision 和时间、每种 fact 的数量、最新十条 fact 及各自的起因，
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

通过条件：第一个开头行写着 `resumed …/s7a/world.sqlite at revision …`；两行 `history` 完全相同（先跑三天再跑两天，等于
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

应看到：列表里是 `alice lm → rule (run hosts no out-of-process model)`，运行开头行以
`(11 rule); alice: lm → rule (run hosts no out-of-process model)` 结尾，运行正常结束，Alice 由她的后备 `rule` 驱动。
世界从不需要模型。（这个示例列表替换了 Market Town 自己的 `decisions.yaml`，所以它的运行没有起床错开；这是列表的选择，
不是故障。）

### 检查 10 — 会记事的 LM seat（A-5、A-6）· main；qwen；luna

这项检查每个模型跑一次：通过 Ollama 的固定本地模型（`qwen`），以及 OpenAI `gpt-5.6-luna`（`luna`）。你在 2026-12-06 裁定两个
都必须通过。每个模型用自己的文件夹，让它的世界和记忆互不相干：

```sh
TQ=$T/qwen; TL=$T/luna; mkdir -p $TQ $TL
```

**每个模型的配置**都是复制示例后做三处改动。需要 `[budgets]`，是因为默认值（每个 seat 每小时 20 次调用、每天 30 000 个
token）大约七次决策后就会让 seat 停下，余下时间退回 `rule`。

1. `$TQ/local.toml`（qwen）：
   - 复制 `cognition/lm-controller/examples/local.toml`；
   - 在 `[backends.local]` 下设 `model = "qwen3.5:9b-q4_K_M-mwgate"` 和 `structured_output = "json_schema"`，
     和 #565 的 live gate 跑这个模型时一样；
   - 加上下面的那一段。
2. `$TL/local.toml`（luna）：
   - 复制同一个示例；
   - 在 `[tiers]` 下设 `social = "luna"`；
   - 在 `[recording]` 下设 `mode = "record"` 并加 `cassette = "calls.jsonl"`，这样每次调用和它的 token 数都有记录；
   - 把 `[backends.local]` 换成下面的 `[backends.luna]` 一段，并加上同样的 `[budgets]` 一段。

```toml
[backends.luna]
preset    = "openai"                 # key_env = OPENAI_API_KEY, read from the environment only
model     = "gpt-5.6-luna"
reasoning = "off"

[budgets]
calls_per_wall_hour = 120
tokens_per_wall_day = 2000000
```

**依次跑每个模型**（`X` 是 `$TQ` 或 `$TL`）。在 checkout 根目录开两个终端，最后再用第三个终端查看。终端 1 运行无界面的世界，
Alice 用语言模型，其他人用规则：

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $X/lm
```

终端 2 运行 LM controller。配置里的相对路径以文件所在目录为准。luna 要先只在这个 shell 里载入 key：
`set -a; . ~/.config/mineworld/secrets.env; set +a`。不要打印 key。

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $X/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $X/local.toml
```

让它跑十分钟（Market Town 的时间倍率是 12，约两个模拟小时），让居民在咖啡馆和 Alice 说话。先在终端 2 按 Ctrl-C，再在终端 1
按 Ctrl-C。终端 2 的最后一行统计了发生的事：`alice: consults N, acted M, …`。然后：

```sh
$MW inspect $X/lm --last 3 | grep -E '^world|^head'      # 世界实例 id，以及 t<秒> 形式的最新时间
uv run mineworld-memory inspect $X/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace > $X/recall-1.txt
$MW perceived worlds/market-town --save $X/lm --person alice > $X/alice-perceived.txt
$MW perceived worlds/market-town --save $X/lm --person alice --json > $X/alice.jsonl
grep '"speaker":{"entity":"10"' $X/alice.jsonl | grep -oE '"utterance":"[^}]*' | tail -8
```

- `<instance>` 是 server 打印的世界实例：`$X/cognition-state/` 下唯一的那个文件夹。
- `<seconds>` 是去掉 `t` 的最新时间。
- 实体 10 是 Alice。

然后用同样两条命令重新启动终端 1 和 2。不要再复制 `local.toml`。跑五分钟，像前面一样停下两边，再在新的最新时间用同样的方法
写出 `recall-2.txt`。

每个模型的通过条件：
- 终端 1 打印了 `alice: lm → rule (in-server until the model's process takes the seat over)`；
- 终端 2 的统计里 `acted` 大于零，说明 Alice 通过模型说了话；
- trace 引用的每个 fact 编号（`recall-1.txt` 里的 `NNN: held` 行）都是 `alice-perceived.txt` 第一列里的 fact 编号，说明
  Alice 只记得她感知到的事；
- 重启后终端 1 打印了 `resumed …`；
- `recall-1.txt` 里的每个人也都在 `recall-2.txt` 里，交流次数不少于之前。

停掉模型（或者根本不启动），Alice 继续按 `rule` 生活，检查 9 已经说明了这一点。

`68a312f05` 的例子（2026-12-06）：

| | qwen `qwen3.5:9b-q4_K_M-mwgate` | luna `gpt-5.6-luna` |
| --- | --- | --- |
| 第 1 次，10 分钟 | consults 16，acted 11，无效回答 2，后备 1 | consults 39，acted 37，无效回答 1，后备 0 |
| 第 2 次，5 分钟 | consults 14，acted 13，无效回答 0，后备 0 | consults 11，acted 10，无效回答 0，后备 0 |
| recall 1：引用的编号里 Alice 感知过的 | 32 / 32 | 34 / 34 |
| 重启后仍记得的人 | 11 / 11；Bob 24 → 51 次交流，Grace 33 → 48 | 11 / 11；Bob 31 → 50 次交流，Grace 39 → 55 |
| Alice 说的话（例子） | "Morning, Grace. Coffee's ready."；"Good morning, Grace. I remember you." | "I remember. You asked if I'd been here long, and I said I was meant to start at five-thirty." |
| 花费 | US$0 | US$0.0236：51 次调用，92 718 个输入 token、4 204 个输出 token |

在这个版本上第一次运行时，复制了 `local.toml` 而只改了 `model`。那次失败了：14 次决策里，Alice 通过模型行动 0 次，无效回答
14 次（`not_offered`、`unknown_person`、超时）。大约七次决策之后，默认的 token 预算拒绝了之后的所有调用（`tokens_per_wall_day`）。
上面的配置改动就是让这项检查通过的原因。

Alice 的回复是否用上了她记得的内容，由 #565 自己的 gate 验收：它的纠正记忆场景，以及它在固定 qwen 模型上的 live gate 9。
这项检查说明记忆被保存、可追溯、跨重启保留。在 luna 的运行里，Alice 的话引用了这次会话里早先别人对她说过的内容。

## 3. 要回报什么

每项检查：编号、PASS / FAIL / NOT RUN，每个 FAIL 附上实际打印的内容。并写上编译二进制所用的 commit
（`git rev-parse --short HEAD`）。

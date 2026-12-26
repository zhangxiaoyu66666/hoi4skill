# 共享核心 Wave 2 重构验证记录

以本地提交 `5ca876bd` 为起点。使用常规工作区、Cargo 默认配置和现有目标目录。CLI 在同一工作区启用完整特性，所以嵌入形态另用 `-p hoi4skill-core` 检查。

## 各阶段结果

| 阶段 | 变更和验证重点 | CLI 测试 | 核心单测 | 集成测试 | 文档测试 | 仅启用 excel 的核心元数据 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 原始快照 | 编译时包含大型 Mod 编排 | — | — | — | — | 约 8.38 MB |
| 1 · `7c6a9113` | 特性拆分、稳定门面、合并修复查询及 JSON 数组解析 | 1009 | 21 | 0 | 2 | 3.46 MB |
| 2 · `4aeeb783` | 补丁、增量预览、路径保护及磁盘回滚 | 1009 | 27 | 0 | 2 | 3.60 MB |
| 3 · `4986ff9d` | 带位置的结构化诊断和脚本语义遍历 | 1009 | 29 | 0 | 2 | 4.42 MB |
| 4 · `b1e73bf5` | 四类 IR、Serde 报告及 12 个 clap 入口 | 1011 | 33 | 0 | 2 | 4.87 MB |
| 5 | 黄金样例、错误传播、比较表达式、文档归档和跨仓验证 | 1011 | 34 | 3 | 2 | 4.88 MB |

上述各行测试均为实际通过数，未跳过失败用例。每个阶段均执行 `cargo test --workspace` 和 `cargo clippy --workspace --all-targets -- -D warnings`。第二阶段首次回归暴露 14 个缺失子目录的旧写入场景，修正相对路径基准后全量复测通过。第三阶段移动了两个文件中的测试模块，第四阶段缩小了大型命令枚举的栈占用，两次均复查了严格 Clippy。

第五阶段的首个诊断样例也触发了额外的模板完整性检查。补齐测试输入的模板字段后仍断言完整的 v1 报告。新增宿主读取失败用例复现了 `Read` 被转换成 `Analysis` 的问题，再验证四个规划入口共用的草稿和内部生成器保留类型。旧式磁盘调用仍按原契约导出字符串错误。

## 编译与接口

```text
cargo fmt --all -- --check
cargo check -p hoi4skill-core --no-default-features
cargo check -p hoi4skill-core --features excel
cargo check -p hoi4skill-core --features cli-workflows
cargo check --workspace --all-targets
cargo test -p hoi4skill-core --test golden_contracts
cargo test -p hoi4skill-core --test overlay_errors
cargo test -p hoi4skill-core trigger_comparisons_resolve_mod_defined_operands --lib
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p hoi4skill-cli
```

以上命令通过。直接依赖从默认 5 个、表格 7 个变为 6 个和 8 个，增加的 `diffy` 用于 unified diff。按最终 Cargo 生成的依赖清单（`.d`）去重，默认、表格和完整构建分别纳入核心目录下 75、76 和 119 个 Rust 文件。表格相对默认只增编 `focus_excel.rs`，相对完整形态少编 43 个文件、72,453 行源码，其中包括 `large_mod` 的全部 9 个文件。公开工作流继续在 CLI 启用。

另用两个隔离的外部 Rust 调用方，直接引用清单中的顶层符号。对上面默认核心与表格核心的 `.rmeta` 分别执行 `rustc --edition=2021 -D warnings --crate-type lib --emit=metadata --extern hoi4skill_core=<metadata> -L dependency=<deps> <consumer.rs>`。默认形态 49 个符号、表格形态 52 个符号均通过。此检查覆盖根路径名称和可见性。宿主实际签名与行为由下游构建和测试验证。

上表以 `cargo check` 生成的核心 `.rmeta` 文件字节数计算十进制 MB。最终默认 4,738,178 字节，表格 4,877,876 字节，工作区完整形态 10,481,139 字节。表格形态相对重构前约减少 42%，与同一版完整形态相比约减少 53%。元数据大小只能反映部分编译产物。现有缓存和共享机器负载不同，没有据此推算冷编译或启动速度。

以核心源码为范围，`git grep -hoE 'json_(str|array)\('` 的调用文本由 3495 处降至 3423 处，资源、本地化和逻辑审计三个模块合计由 40 处降至 0 处。`git grep -hoE 'Result<[^;]*, String>'` 的单行文本匹配由 502 处降至 488 处。两项均为源码文本计数，未计入分行类型。旧式 CLI 编排仍有手写 JSON 和字符串错误。校验拆为 19 个文件，最大 450 行。非脚本诊断仍可在产生时分类，没有真实源位置的诊断保留空范围。

## 真实索引和隔离文件

先用 Rust CLI 的 `detect-hoi4-path` 与 `clausewitz-reference --game-root <game>` 读取本机游戏及脚本参考。使用 [IR 样例](../crates/hoi4skill-core/tests/golden/authoring_ir.v1.json) 在三个新建临时目录分别验证第四阶段、第五阶段初版和比较表达式修正后的最终构建。游戏安装与用户 Mod 保持只读。

```text
hoi4skill schema --output schema.json
hoi4skill scaffold --name "IR smoke" --output <scratch>
hoi4skill apply-ir --input ir.json --mod-root <scratch> --game-root <game> --strict-code-index --no-auto-mod-paths --dry-run --output preview.json
hoi4skill apply-ir --input ir.json --mod-root <scratch> --game-root <game> --strict-code-index --no-auto-mod-paths --output applied.json
hoi4skill validate <scratch> --game-root <game> --strict-code-index --no-auto-mod-paths --output checked.json
```

预览后只有原始描述文件。应用生成动态修正、初始化效果、事件挂载、好感度修正、脚本本地化、事件和简体中文 YML 共 7 个文件。三轮的输出逐字节相同，预览与黄金差异一致，单独的严格校验均返回 `hoi4skill.validation_report.v1`、0 错误、0 警告。未启动游戏检验事件触发、作用域或界面效果。手工在其他文件注册的同一挂载仍需审查。磁盘事务要求单写者，不提供断电恢复。

## 下游宿主

在桌面仓库根目录执行下列检查。第 1 阶段验证宿主正常构建，后续中间阶段在引擎工作区回归，桌面端全目标验证集中在收尾。

```text
cargo check --manifest-path M:\xiaxia-devtools\src-tauri\Cargo.toml
cargo tree --locked --offline --manifest-path src-tauri/Cargo.toml -e features -i hoi4skill-core --depth 2
cargo tree --locked --offline --manifest-path src-tauri/Cargo.toml -i zip@4.6.1 --depth 1
cargo tree --locked --offline --manifest-path src-tauri/Cargo.toml -i zip@7.4.0 --depth 2
npm run check:architecture
npm run check:xiapack-contract
npm run check:opencode-contract
npm run verify:native-licenses
```

首轮宿主检查通过，依赖树仅启用 `default` 和 `excel`。锁文件中的核心新增一条指向已有 `diffy` 的依赖。架构、XIAPACK 和 OpenCode 检查通过。原生许可证材料首次检查提示过期，先用 `cargo-about 0.9.3` 独立生成，证实清单字节完全一致后运行 `node scripts/build/prepare-native-licenses.mjs`。仅校验记录的 `inputSha256` 改变，主程序与审查工具的复验均通过。授权、依赖和本地覆盖建议见[跨仓接入说明](embedding.md)。

最终宿主验证使用原工作区的构建目录。

```text
cargo check --manifest-path M:\xiaxia-devtools\src-tauri\Cargo.toml --workspace --all-targets --locked
cargo test --manifest-path M:\xiaxia-devtools\src-tauri\Cargo.toml --locked -p xia-agent-backend --lib hoi4_engine
```

首次全目标检查报告缺失目标目录中的 `libtauri-32849b8c7a2d8061.rmeta`，出现 E0460 和 E0463。等现有编译结束后从同一目标目录复跑，Cargo 补齐文件，第一次完整复查用时 3 分 33 秒。比较式修正后的锁定全目标检查用时 1 分 34 秒，两次均无警告。宿主目标目录中核心的检查元数据从 8,425,531 字节变为最终的 4,883,009 字节。未对比相同缓存温度下的构建时长。

宿主过滤运行 `hoi4_engine` 得到 3 个通过、0 个失败、5949 个其他测试未运行。首次测试程序的构建耗时 22 分 06 秒，包含共享缓存丢失后重新编译的依赖。首次用例执行耗时 4.05 秒。比较式修复后再运行同一条命令，编译耗时 3m 05s，测试耗时 2.18s，同样全部通过。内存草稿、索引复用和取消、游戏脚本文档刷新均通过。内存测试默认只断言预算上限，以下数据来自单独开启真实数据分支的复跑。

### 真实父层与内存

使用刚编译的后端测试程序，在独立进程设置 `XIA_HOI4_AUDIT_GAME` 为本机 1.20.2.1 游戏根目录，`XIA_HOI4_MEMORY_PARENTS` 为按顺序用竖线连接的两个创意工坊根目录。执行 `--exact backend::hoi4_engine::memory_benchmark::real_overlay_memory_budget_and_project_switch --nocapture --test-threads=1`。仅在临时项目的内存视图中提升各自最大的一个国策文件。保留各 Mod 的来源和替换声明。

| 只读父层 | 有效清单条数 | 抽样文件字节 | 静态错误 / 警告 | 切换时释放的缓存 |
| --- | ---: | ---: | ---: | ---: |
| Kaiserreich 1.7.2 · 1521695605 | 100093 | 716168 | 0 / 1 | 19.31 MiB |
| The New Order 1.10.0c · 2438003901 | 115189 | 805331 | 1 / 1 | 16.80 MiB |

真实基准耗时 118.16 秒，内存断言通过。在 16 GiB 预算档，跟踪到的缓存峰值 361.20 MiB，上限 512 MiB。两次切换后再触发内存压力，受管缓存均回到 0。进程私有内存采样峰值为 2059.50 MiB，工作集高水位为 1867.12 MiB。两次源文件诊断均为 0，对象上下文均返回 `partial`。这些观测不等同于整包验证或完整语义往返。

### 比较式回归

用同一个独立 Rust 调用方分别链接第 1 阶段、首次整合及修正后的核心。先调用 `build_game_index_with_mod_paths` 建立游戏和单个父层的有效索引，再把原始国策文件作为唯一项目候选交给 `validate_overlay`，开启 `ProjectCheck` 和 `strict_code_index`。这个调用方没有附加宿主的临时项目元数据。另在宿主复用任务开始前已有的测试程序，按相同参数运行内存基准。

第 1 阶段的文本检查只提取赋值键。最初的 AST 遍历同时访问比较运算符，把 `social_liberal > 0.35`、`arms_factory > 0` 等操作数作为普通命令查找，导致 Kaiserreich 增加 12 条误报。新单测先复现了 3 条额外错误，随后改为根据运算符、标量类型和有效索引内的意识形态及建筑 ID 决定是否为比较操作数。未知比较项、同名非法赋值和未知命令仍报告原行号。无硬编码 Mod 名称。

TNO 的 `TNO_Guangdong_shared.txt` 第 23168 行等位置调用 `GNG_Japanese_Intervention_Change`，而 `TNO_Guangdong_scripted_effects.txt` 第 24238 行定义的是 `GNG_Japanese_Intervention_change`。保留原有未解析引用诊断。未改动创意工坊文件，也未验证游戏运行时对大小写的处理。

独立核心回放的错误 / 警告从第一阶段的 0 / 0、1 / 0 变为 12 / 0、1 / 0，修正后恢复为 0 / 0、1 / 0。数量及逐条前 350 个字符与第一阶段输出逐字节一致。宿主验证数据如下。

| 宿主后端测试程序 | Kaiserreich 错误 / 警告 | TNO 错误 / 警告 | 受管缓存峰值 | 耗时 |
| --- | ---: | ---: | ---: | ---: |
| 本轮开始前已有的程序 | 0 / 1 | 1 / 1 | 361.20 MiB | 157.11 秒 |
| 首次整合 | 12 / 1 | 1 / 1 | 361.82 MiB | 188.81 秒 |
| 最终修正 | 0 / 1 | 1 / 1 | 361.20 MiB | 118.16 秒 |

两次用最终核心单独校验宿主基准生成的临时项目描述文件，均得到 0 错误、1 条缺少 `supported_version` 的警告。独立回放仅提升国策文件，所以不出现这条警告。各轮可能受并发编译、索引与文件系统缓存影响。时间用于复现定位，不能据此推断加速比例。

# hoi4skill 清理清单（交给 DS 执行）

检查日期：2026-11-16。本文仅为清单，尚未执行删除。

用户要求：清理上一轮“优先考虑”的项目，保留全部源码和现有可执行文件。仅授权下列 7 项，不扩大范围。预计释放约 **3.91 GiB**，实际以执行时统计为准。

## 清理范围

| 序号 | 绝对路径 | 扫描大小 | 处理要求 |
| --- | --- | ---: | --- |
| 1 | `M:\hoi4skill\hoi4skill-cli\target\debug\incremental` | 2400.62 MiB | 删除此增量编译缓存目录；保留同级的程序及其他构建结果。 |
| 2 | `M:\hoi4skill\hoi4skill-cli\target\release-fast\incremental` | 1498.57 MiB | 删除此增量编译缓存目录；保留同级的程序及其他构建结果。 |
| 3 | `M:\hoi4skill\_scratch\real_game_index.json` | 44.81 MiB | 删除此生成的游戏索引文件。 |
| 4 | `M:\hoi4skill\_scratch\clausewitz-library` | 60.20 MiB | 删除此生成的参考库目录；扫描时含 `index.tsv`、`manifest.json`、`snippets.dat`。 |
| 5 | `M:\hoi4skill\二维码` | 0.32 MiB | 删除其中重复的 `qq群.jpg` 和 `支付宝.jpg`，然后仅在目录为空时删除目录。执行前确认与下文保留副本的哈希一致。 |
| 6 | `M:\hoi4skill\.tmp-localisation-glossary-e2e` | 0 | 扫描时仅剩空目录树。确认仍无文件后，删除此空目录树；若出现文件则跳过并报告。 |
| 7 | `M:\hoi4skill\.hoi4skill\empty_validation_placeholder.tmp` | 0 | 确认仍为空文件后删除。 |

## 必须保留

- 全部源码、配置、文档及 Git 历史，包括未提交和未跟踪的文件。尤其保留 `hoi4skill-cli\src\clausewitz_syntax.rs`，以及已有改动的 `Cargo.toml`、`Cargo.lock`、`game_index.rs`、`lib.rs`、`tests.rs`、`validate.rs`。
- 所有现有可执行文件，包括 `target\debug\hoi4skill.exe`、`target\release\hoi4skill.exe`、`target\release-fast\hoi4skill.exe` 以及其他位置的现有 `.exe`。若清理目标内出现 `.exe`，跳过该项并报告。
- 重复二维码的正式副本：`M:\hoi4skill\assets\qr\qq-group.jpg` 和 `M:\hoi4skill\assets\qr\alipay.jpg`。两组文件在本次扫描时 SHA-256 分别一致。
- 清单以外的全部内容，包括旧安装包、`generated`、`.hoi4skill_smoke`、研究资料、`kr`、`tno`、`.git`，以及 `.hoi4skill` 和 `_scratch` 下的其他文件。

## 执行说明

1. 开始前确认没有正在使用上述缓存的 Cargo/Rust 编译；有则等待结束。
2. 删除前核对每个目标解析后的绝对路径仍位于 `M:\hoi4skill` 内；不要跟随符号链接或目录联接删除其他位置。
3. 使用 PowerShell 原生文件操作和 `-LiteralPath`，按上表逐项处理。不要执行 `cargo clean`、`git clean`，不要删除整个 `target`、`_scratch` 或 `.hoi4skill`。
4. 清理前后核对源码与现有 `.exe` 未发生变化；保持已有未提交改动，不做回滚、格式化或重新编译。
5. 完成后列出已删除项、跳过项、实际释放空间和保留检查结果。文件被占用、路径异常或内容不符时，跳过对应项并说明，不扩大删除范围。

影响：下次编译需要重新生成增量缓存；游戏索引和参考库在需要时通过现有 `hoi4skill` 命令重新生成。现有程序应保留并可继续使用。

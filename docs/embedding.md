# 嵌入式接入与发布前核对

## 编译边界

桌面后端只需带 `excel` 的核心。需要排查意外启用的功能时，在宿主根目录运行 `cargo tree --manifest-path src-tauri/Cargo.toml -e features -i hoi4skill-core`。同一张依赖图里 [Cargo 会合并普通依赖要求的特性](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification)。宿主应单独构建，避免引入 CLI 的 `cli-workflows`。四个宿主入口继续使用根导出的文件层、可取消索引、校验、审计、导入和创作接口。

宿主提供每个虚拟路径的有效来源和版本。用 `plan_authoring_ir` 或其他 `plan_*` 生成补丁，调用 `PatchSet::preview` 检查增量索引和校验结果。仅在用户完成预览、审查并明确保存后提交。调用方负责互斥写入和提交后的项目刷新。补丁可携带原始文件内容，避免将其完整写入日志。虚拟源返回的 `EngineError::Read` 与 `EngineError::Cancelled` 会跨规划入口保留到宿主。

`Diagnostic` 保留 `raw`、`message`、`subject`、`classification` 和原有展示级别。旧版消费者可继续筛选 `errors` 与 `warnings`。报告会保留同一旧消息在不同位置的诊断。是否阻断仍应看 `ok` 和有效错误数组。行列包含 UTF-8 BOM 偏移的处理规则见[仓库说明](../README.md)。不带源 token 的诊断与无法解析的脚本仍可使用旧检查，位置不可靠时不填充范围。

## 依赖固定方案草稿

先给通过验收的提交创建并发布不可移动的标签。下面的 `core-v0.30.7-wave2` 仅为拟用名。切换前验证远程标签确实指向该提交。发布依赖可写在宿主后端的 Cargo.toml。

```toml
[dependencies]
hoi4skill-core = { git = "https://github.com/zhangxiaoyu66666/hoi4skill.git", tag = "core-v0.30.7-wave2", version = "=0.30.7", default-features = false, features = ["excel"] }
```

本地开发时，给宿主根目录的 Cargo 配置提供以下覆盖。路径按开发者机器填写。可使用未跟踪的 `.cargo/hoi4skill-local.toml` 并显式传给 `--config`，避免把绝对路径写进共享配置。Git 依赖需要按同一个源 URL 指定覆盖。现有 `[patch.crates-io]` 对 Git 来源无效。从宿主根目录传入 `--manifest-path` 时应考虑 Cargo 从调用目录向上查找配置的规则。见 [Cargo 依赖覆盖](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html) 和 [Cargo 配置层次](https://doc.rust-lang.org/cargo/reference/config.html#hierarchical-structure)。

```toml
[patch."https://github.com/zhangxiaoyu66666/hoi4skill.git"]
hoi4skill-core = { path = "E:/hoi4skill/crates/hoi4skill-core" }
```

```text
cargo --config .cargo/hoi4skill-local.toml check --manifest-path src-tauri/Cargo.toml --workspace --all-targets
```

发布前撤掉本地覆盖，重新解析并检查宿主锁文件中的 Git 提交与标签。保留发布锁文件，更新宿主的原生依赖清单及校验记录，再在未配置本地覆盖的机器运行 `cargo check --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked`。本地覆盖会改变锁文件来源，审查时应排除这种临时差异。

## 压缩库

当前开源工作区要求 `zip 7.2.0` 并锁定 7.2.0。宿主的 `xia-agent-backend`、`xia-package-core` 直接依赖 4.6.1，独立的 `services/review-inspect` 也锁定了 4.6.1。核心和 `calamine 0.35.0` 解析到 7.4.0。两个大版本共存。建议先用 `cargo tree -i zip@4.6.1` 和 `cargo tree -i zip@7.4.0` 核对调用者，在独立变更里一起试升三处直接依赖，核对 `src-tauri/Cargo.lock` 与 `services/review-inspect/Cargo.lock`。建议使用下列同一范围。保留 deflate，按实际使用的压缩方法核对特性。

```toml
zip = { version = "7.2.0", default-features = false, features = ["deflate"] }
```

验证工作簿、绘图标签、DOCX、XIAPACK 打包和审查、归档读写、非 ASCII 文件名、损坏归档及路径边界。两仓独立锁定时，版本范围相同仍可解析到不同补丁或次版本。需要逐版本一致时，再同步两份锁文件的已验证版本。

## 授权建议草稿

仓库和两个 Rust 包沿用 `GPL-3.0-only`。闭源宿主的 `UNLICENSED` 标记本身没有授予额外的分发权。分发包含静态链接核心的桌面程序时，应核对整个组合作品适用的授权、源代码提供义务和额外许可。单纯内部构建与向他人分发要分别判断。见 [GPLv3 第 2、5、6、7 条](https://opensource.org/license/gpl-3-0)。

建议在核对核心代码、移入核心的 CLI 代码和每位外部贡献者的再授权权利后，为指定桌面产品留存单独的授权文件。供权利人及法务审阅的措辞如下。

> 权利人授权指定桌面产品的发布主体，在约定版本和范围内复制、修改、静态链接并以闭源形式分发 hoi4skill-core。公开版本继续适用 GPL-3.0-only。第三方依赖和素材仍依各自许可使用。具体权利人、被授权主体、提交范围、期限及分发条件以双方签署的文件为准。

此草稿未授予任何权利。发布前同时复核第三方清单。新增的 `diffy 0.5.2` 在本地锁定版本的包清单中声明 `MIT OR Apache-2.0`，建议在引擎依赖表中补列。原生许可证材料校验通过只能证明清单与构建输入一致。

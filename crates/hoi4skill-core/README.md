# hoi4skill-core

桌面后端可通过 Cargo 的 `path` 依赖直接调用引擎。默认只引入 `bincode`、`jomini`、`rayon`、`serde`、`serde_json`、`diffy` 六个直接依赖。读取 Excel 时启用 `features = ["excel"]`，由此增加 `calamine` 和 `zip`。CLI 同时开启这个特性和 `cli-workflows`。后者只负责跨文件批处理、大型 Mod 蓝图和工作包、脚手架、发布门禁及命令编排。默认与 `excel` 构建都不会编译 `large_mod`。两个特性可以独立开启。

嵌入端使用稳定门面 `overlay`（清单与取消）、`engine`（索引、解析与知识库）、`validation`（校验与运行日志）、`ir`（结构化创作）、`audit`（资源、本地化与逻辑）和 `patch`（预览与提交）。这些入口保留根路径导出。诊断位置通过 `validation::SourceSpan` 获取。内部实现模块不属于嵌入 API。仅 CLI 使用的旧式扁平导出由 `cli-workflows` 提供。宿主无需启用它。

嵌入调用不能直接导入内部扫描器。

```compile_fail
use hoi4skill_core::scan;
```

## 错误与报告

新调用方使用 `EngineResult<T>`，可区分取消、读取失败和分析错误。需要以字符串返回错误的宿主仍可使用下面三项原有接口。它们只在返回前转换错误，解析逻辑共用。

| 调用场景 | 返回 `EngineResult` | 原接口 |
| --- | --- | --- |
| 读取文本 | `try_read_utf8_lossy` | `read_utf8_lossy` |
| 读取表格（`excel`） | `try_read_spreadsheet_text` | `read_spreadsheet_text` |
| 解析国策表格（`excel`） | `try_parse_focus_excel` | `parse_focus_excel` |

v1 报告通过 Serde 序列化。组合已有子报告时，`serde_json::value::RawValue` 会校验 JSON 并保留原有字段顺序。读取时按对象关联诊断、路径和行号。普通字符串数组保留原始顺序和重复项，`parse_json_string_array_field` 仍返回去重后的集合。

## 一次请求

```rust
use hoi4skill_core::{
    EngineError, GameIndexProfile, IndexSnapshot, MemorySourceOverlay, SourceLayer,
    ValidationOptions, ValidationPurpose, validate_overlay, build_mod_index_overlay, impact_overlay,
};
use std::sync::atomic::AtomicBool;

# fn main() -> Result<(), EngineError> {
let cancel = AtomicBool::new(false);
let mut files = MemorySourceOverlay::new();
files.insert_text(SourceLayer::ProjectMod, "common/scripted_effects/test.txt", "example = { }")?;
let snapshot = IndexSnapshot::build(&files, GameIndexProfile::Full, &cancel)?;
let index = snapshot.index();
assert!(index.effects.contains("example"));
let diagnostics = validate_overlay(
    &files, &index,
    ValidationOptions { strict_code_index: true },
    ValidationPurpose::ProjectCheck, &cancel,
)?;
assert!(diagnostics.errors.is_empty());
let symbols = build_mod_index_overlay(&files, &cancel)?;
let impact = impact_overlay(&files, &symbols, Some("example"), None, 80, 200, &cancel)?;
assert_eq!(impact.seed_symbols.len(), 1);
# Ok(())
# }
```

## 有效文件与草稿

- 宿主负责挂载 DLC、处理父 Mod 顺序和 `replace_path`，再提供有效清单。路径相对虚拟根目录，拒绝绝对路径和上级目录。虚拟路径与文件实际存放位置相互独立。
- [MemorySourceOverlay] 按 `ProjectMod > ParentMod > Dlc > Game` 选择同路径的文件。用 `insert_disk` 注册物理路径，按需读取。用 `insert_bytes` 或 `insert_text` 加入草稿。同层内存内容优先，同层同类以后一次插入为准。删除后如需恢复下层，请重新提供当前胜出的条目。YML 字节保留 BOM。
- [FsSourceOverlay] 表示一个实目录。也可以自行实现 [SourceOverlay]，例如按需读取压缩包。每次操作期间清单及其字节须保持一致。在宿主读取长数据时也应轮询 [CancelProbe]。
- [validate_overlay] 只检查项目层，继承层提供符号和纹理。清单可以省略描述文件，提供时会检查其元数据。磁盘入口 [validate_mod] 仍检查描述文件是否缺失。文本对齐只匹配项目输出。逻辑审计和 impact 分析使用整个有效树。
- 调用 [validate_authoring_ir_in_memory] 可直接校验 [AuthoringIr]。显式传入输出路径的旧式写入函数仍会修改磁盘。

## 预览与提交

用 `plan_authoring_ir`、`plan_focus_layout`、`plan_event_cards` 或 `plan_feature_cards` 从有效清单创建 [PatchSet]。`preview` 在新一代 [MemorySourceOverlay] 中应用改动、增量刷新 [IndexSnapshot] 并执行 [validate_overlay]。用 `unified_diff` 审查结果，检查 `report.errors`，再由宿主明确调用 `commit_to_disk`。`apply-ir --dry-run` 提供 `preview_diff`，不发布文件。

编辑保存原始字节。提交拒绝重复路径、越界、链接和前置内容冲突。内存预览拒绝覆写继承层，落盘根目录必须由宿主指定为当前项目。写入期间应由调用方串行化同一项目的写操作。取消、写失败和 apply-ir 写后校验失败会逆序回滚，进程崩溃或断电恢复不在保证范围内。

## 任务、更新与预算

每个任务传入独立的取消标记，可在线程间共享 `Arc<AtomicBool>`，取消时将其置为 true。探针返回 [EngineError::Cancelled]。这是协作式取消，正在执行的一次系统读取或解析器调用可能先完成。诊断错误保存在 [Reporter]，读取失败和取消通过 [EngineResult] 返回。

只需常驻索引时使用 [GameIndex::from_overlay]。需要增量更新时使用 [IndexSnapshot::updated]，传入新清单及原路径上内容变化的路径列表。新增、删除与层级变化自动识别。仅重读变化的文件，重新合并各路径贡献并计算派生符号。取消或失败不会替换旧快照。传给校验、引用分析的索引必须与清单属于同一版本，修改事件等内容后也应重建 [ModIndex]。

[GameIndex::estimated_heap_bytes] 估算字符串、集合、分层诊断与当前查询缓存。按共享指针去重，在查询缓存增长后重新采样。[IndexSnapshot::estimated_heap_bytes] 已包含汇总索引和各路径贡献，跨代共享的贡献按每代独立保守计入。宿主另行计入源字节、ModIndex、并发任务工作内存与分配器开销。16 GB 预算、缓存淘汰和任务调度由宿主控制。

## 导入和审计

所有 `*_overlay` 入口都接受借用的 [SourceOverlay] 和 [CancelProbe]。传入 [NeverCancel] 可关闭协作式取消。宿主可以按需实现 [SourceOverlay::files_in] 和 [SourceOverlay::read_prefix]，原有实现只需提供清单和读取方法。

| 调用 | 输入及返回值 |
| --- | --- |
| 国策 | [parse_focus_layout_with_rewards] 接收文本。启用 `excel` 时可向 `parse_focus_excel` 传入工作簿字节和可选工作表名。二者都生成 [FocusLayout]。使用 [focus_layout_json] 或 `focus_excel_layout_json` 生成 CLI 的 `focuses`、`safety` 等字段。Excel 报告中的源路径仅用于展示。 |
| 本地化和 GFX | [loc_audit_overlay] 和 [gfx_audit_overlay] 先在整个有效树中解析引用。开启 `changed_only` 时，传入非空相对路径列表，结果仅列出相关问题，统计总数仍覆盖全树。GFX 使用清单匹配纹理，读取最多 128 字节的头部用于检查。损坏的纹理单列在 `invalid_textures`。 |
| 功能卡片 | [parse_feature_cards_overlay] 只读取指定虚拟路径。可用 [FeatureCardsReport::to_json] 获取带安全检查的 CLI 报告。 |
| 导入和事件 | [import_mod_ir_overlay] 按节限制结果数。将 `include_localisation` 设为 false 可跳过本地化文件。[event_chain_graph_overlay] 仅解析事件目录。两个入口的 `max_items` 仅限制返回条目，保留总数及节点对未返回目标的引用。 |
| 知识库 | [knowledge_base_refresh_overlay] 接收上次的 `cache_key → hash` 映射，可以从 [parse_previous_knowledge_signatures] 取得。只处理有效清单中胜出的文件，达到上限前依次选取项目、父级、DLC 和本体。虚拟时间戳为 0。若要分别保留多个同路径来源，可为各来源分别提供清单并隔离其签名。 |
| 运行日志 | [runtime_error_baseline] 的返回值可直接传给 [runtime_error_regression]。后者接受可选的 Mod 根目录和变更路径，空列表表示保留所有新增诊断。 |

```rust
use hoi4skill_core::{EngineError, MemorySourceOverlay, NeverCancel, SourceLayer,
    event_chain_graph_overlay, import_mod_ir_overlay};

# fn main() -> Result<(), EngineError> {
let mut source = MemorySourceOverlay::new();
source.insert_text(SourceLayer::ProjectMod, "events/draft.txt",
    "add_namespace = demo\ncountry_event = { id = demo.1 }")?;
let ir = import_mod_ir_overlay(&source, 1000, false, &NeverCancel)?;
let graph = event_chain_graph_overlay(&source, 1000, &NeverCancel)?;
assert_eq!(ir.events[0].id, graph.nodes[0].id);
# Ok(())
# }
```

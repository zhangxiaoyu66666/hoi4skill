# Overlay performance and validation parity

Run the ignored integration test from the workspace root with the default Cargo target and release profile.

```powershell
cargo test -p hoi4skill-core --release --test overlay_perf -- --ignored --nocapture
```

The fixture has 512 groups in Game and ParentMod and 80 in ProjectMod. Each group has a focus tree, ideas, a sprite file and English localisation. Three additional project trees each contain 3,600 focuses and exceed 512 KiB. There are 2,371 virtual files, 71,040 localisation keys and 4,736 sprites. Data generation, heap sampling and result destruction are outside the timers. The changed file grows from 32 to 33 focuses.

The first table records medians of three separate processes on the same Windows host with 12 logical CPUs. Other builds can affect wall times. Cold build means an empty snapshot cache with bytes already in memory. Full validation uses strict ProjectCheck on project files. The index and audit APIs consume the entire effective tree. Heap numbers use the core's conservative allocation estimates in MiB, counted once per snapshot. These are distinct from process working set and from peak temporary allocations.

The compatibility accessor is measured separately because existing desktop callers request an owned flat GameIndex immediately after updating. The original API has no targeted validation operation. Use the interleaved comparison below for the headline ratios.

| Wave | Build ms | Update ms | index() ms | Full ms | Target ms | ModIndex ms | Loc ms | Gfx ms | Logic ms | Snapshot MiB | With flat index MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 (5fc2fb8f) | 601.373 | 269.322 | 0.000 | 617.591 | — | 673.710 | 718.465 | 155.303 | 521.307 | 91.899 | 91.899 |
| 1 | 91.437 | 25.376 | 67.616 | 257.310 | 1.081 | 212.664 | 343.757 | 45.439 | 191.839 | 18.780 | 64.876 |
| 2 | 126.025 | 28.039 | 78.182 | 307.164 | 0.777 | 365.099 | 438.211 | 67.241 | 276.138 | 18.780 | 64.876 |
| 3 | 106.622 | 26.450 | 55.988 | 285.565 | 0.758 | 152.781 | 211.915 | 33.903 | 139.372 | 18.780 | 64.876 |
| 4 | 79.408 | 15.492 | 55.705 | 279.971 | 0.666 | 145.373 | 176.855 | 33.445 | 169.968 | 11.798 | 57.894 |

## Interleaved comparison

Use this table for speedup claims. The initial wave trials above ran under different build loads on a shared machine. For the follow-up, the five release executables ran serially in five rounds. The first order was 0, 4, 1, 3, 2. Each subsequent round added one modulo five to every wave number so that every version appeared once in each position. The table gives the median of the five process samples per version. Times are in ms. The last column divides the Wave 0 median by the Wave 4 median or gives the estimated heap reduction.

| Measurement | Wave 0 | Wave 1 | Wave 2 | Wave 3 | Wave 4 | Change |
|---|---:|---:|---:|---:|---:|---:|
| Cold build | 265.033 | 98.851 | 107.693 | 99.740 | 79.863 | 3.32× |
| Single-file update | 120.887 | 24.401 | 27.101 | 26.021 | 16.047 | 7.53× |
| First index() export | 0.000 | 54.581 | 69.096 | 59.092 | 61.699 | — |
| Full validate_overlay | 265.383 | 253.703 | 243.800 | 218.506 | 197.378 | 1.34× |
| Single-file target | — | 1.063 | 0.753 | 0.545 | 0.748 | — |
| ModIndex | 249.501 | 229.908 | 250.627 | 150.191 | 131.917 | 1.89× |
| Localisation audit | 375.183 | 359.261 | 334.540 | 179.578 | 177.718 | 2.11× |
| Graphics audit | 51.657 | 54.281 | 55.638 | 28.339 | 29.165 | 1.77× |
| Logic audit | 241.993 | 210.483 | 237.050 | 138.126 | 146.805 | 1.65× |
| Snapshot MiB | 91.899 | 18.780 | 18.780 | 18.780 | 11.798 | 87.2% |
| With flat index MiB | 91.899 | 64.876 | 64.876 | 64.876 | 57.894 | 37.0% |
| Update plus export | 120.887 | 79.179 | 101.324 | 83.967 | 78.398 | 1.54× |

Wave 4 cold samples spanned 64.024–81.587 ms. Update spanned 11.682–18.575 ms, and first target validation spanned 0.605–0.904 ms. The update-plus-export row takes the median of paired sums. It excludes validation. In Wave 4 the median of update plus first target validation was **16.888 ms**. Summing update, export and full validation in each sample produced medians of 404.071 ms in Wave 0 and 261.363 ms in Wave 4. These sums exclude host work and UI rendering. The target timing has no Wave 0 counterpart and cannot be compared directly with a full check.

The first interleaved trial of the in-progress Wave 4 yielded only 2.03× cold speedup (261.569 to 128.925 ms). Profiling three further runs showed 34–39 ms in base reduction plus locale packing, and about 20 ms building derived labels. The final implementation merges sorted locale entries in stable source order, processes project columns while packing the base, resolves labels from borrowed unions, and reconciles sorted manifests linearly. All five versions were retested after this change.

## Using the measurements

- Wave 0 uses the original implementation plus the fixture. The synthetic fixture deliberately references absent definitions. Each timed run emitted 10,883 errors and 11,440 warnings.
- In Waves 1–3 the target timing follows an explicit `index()` export. Wave 4 times the **first** target before any export or full validation. Both snapshot validation APIs borrow the layers directly. A regression test checks that the compatibility cache stays empty.
- `validate_overlay(&source, &index, ...)` still takes a standalone GameIndex and inventories project assets. `validate_snapshot` reuses the snapshot inventory for full validation. `validate_overlay_targets` reads requested winning project files only, uses the snapshot for symbols and checks duplicate IDs and namespaces against project contributions. Use the same immutable source generation for the update and validation. Request a full check when a change can break other files.
- `updated` reconciles the manifest, reparses dirty project files and rebuilds affected columns from retained project contributions. A changed base winner invalidates the frozen base. A host without `SourceOverlay::file_revision` must supply same-size edits in `changed`. In-memory byte entries provide a content revision. Disk-backed entries rely on the caller for same-size changes.
- The owned compatibility view still costs time and memory on first use in each generation. Callers that immediately request `index()` pay both costs. Unchanged desktop call sites that perform full validation cannot receive target-only performance automatically. This experiment exercises the Rust APIs, without changing or timing a desktop window.
- Parseable scripts use one lexical pass over the original lines and one borrowed semantic traversal over the tape. The parser, depth guard, candidate filtering and selected block checks remain. Malformed inputs keep the tolerant fallback. The fused path writes to chunk scans using numeric file IDs. Fallback input is interned before merging.
- The frozen localisation pool, compact name aliases and validation lookup tables are internal. Public and serialized GameIndex fields are unchanged. Cache schema 22 and the six default dependencies are unchanged. The query cache and any exported flat index are included in the snapshot estimate. The estimate covers one snapshot and excludes the source overlay. Simultaneously retained generations can share allocations. Case-folded membership tables last only for the request.
- Parallel workers return at most 16 ordered chunk results per batch, subject to the Rayon pool size. Scheduling uses byte weights. Determinism checks compare single-thread and four-thread outputs and the import test counts winner reads.

## Verification

Each row ran the commands below from the workspace root, followed by the release fixture above.

```powershell
cargo check -p hoi4skill-core --no-default-features
cargo check -p hoi4skill-core --features excel
cargo test -p hoi4skill-core --no-default-features
cargo test -p hoi4skill-core --features excel
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

| Wave | No default features | Excel | Workspace | Both checks and Clippy |
|---|---:|---:|---:|---|
| 0 | 54 | 55 | 1,098 | pass |
| 1 | 57 | 58 | 1,101 | pass |
| 2 | 59 | 60 | 1,103 | pass |
| 3 | 61 | 62 | 1,105 | pass |
| 4 | 63 | 64 | 1,107 | pass |

## Lookup experiment

```powershell
cargo test --release -p hoi4skill-core --lib folded_lookup_cost -- --ignored --nocapture
```

The microbenchmark queries 8,192 character IDs with 4,096 mixed-case probes. Both approaches return 2,731 hits. Three release processes measured 286.252, 290.711 and 303.809 ms for a linear case-insensitive scan and 2.905, 2.486 and 2.620 ms for the request-local table, including construction. The median ratio is 111× on this repeated-lookup workload. Exact matches use the public BTreeSet. The first miss and sets below 64 entries use the linear fallback. The hash table is initialized on a repeat miss, used only for membership and dropped after validation.

## Strict validation on the installed game and Kaiserreich

Steam Workshop item 1521695605, effective VFS, no extra dependency mods. The old release binary was built before the engine edits. Both runs used separate empty application cache directories on E, the same installed game and mod roots, and the same flags. OS file caches were not flushed. The second run may benefit especially from cached texture reads. Concurrent builds and disk load varied. The table compares single runs at the two endpoints. The intermediate Wave 4 trial took 150,321 ms with the same report hash.

```powershell
cargo build -p hoi4skill-cli --release
$env:HOI4SKILL_PROFILE_VALIDATION = '1'
hoi4skill-cli/target/release/hoi4skill.exe validate $mod --game-root $game --strict-code-index --no-repair-context --quiet --output $report
Get-FileHash -Algorithm SHA256 -LiteralPath $report
```

| PROFILE validation | Wave 0 ms | Wave 4 ms | W0 / W4 |
|---|---:|---:|---:|
| game_index | 13,384 | 10,745 | 1.25× |
| texture_resolver | 5 | 3 | 1.67× |
| file_inventory | 811 | 263 | 3.08× |
| file_parsing | 12,491 | 8,592 | 1.45× |
| scan_merge | 435,225 | 17,329 | 25.12× |
| file_scan | 450,786 | 26,713 | 16.88× |
| cross_references | 215,200 | 70,228 | 3.06× |
| validation | 667,238 | 97,214 | 6.86× |
| report_filter | 841 | 523 | 1.61× |
| total | 695,164 | 114,029 | 6.10× |

Phases are nested. Header checks are included in scan_merge. Both commands reported validation failure with the same 3,849 errors, 96,224 warnings and zero filtered baseline messages. The comparison passed. It does not establish that the mod is error free or that it was played in-game.

- Complete JSON in both runs measured 359,742,463 bytes. A streaming byte comparison found no differences. SHA-256 in both runs was `A6B57BE4D411DAC5770811330B74E9EBC92A1A1AD3C352CA49B1485C3F7E20CB`.
- The 330,396 serialized diagnostic entries, hashed in order from just inside the opening bracket through just before the closing bracket, had the same SHA-256 of `2FB2B83BD562FF505939D71FF969E2D86838A7A66F87F47D95D632972CBFB46B`.
- Both independently built validation cache files were also identical by SHA-256 across runs. The final validation process reached a sampled peak working set of 1.63 GiB. The original sampler rounded to whole GiB, so it cannot support a precise process-memory delta. The heap percentages above refer to the synthetic snapshot.

The optional corpus differential also passed on the final revision. It compares the fused and fallback collectors on parseable Kaiserreich text scripts using an empty symbol index, separately from the strict CLI check above.

```powershell
$env:HOI4SKILL_PARITY_ROOT = $mod
cargo test -p hoi4skill-core --no-default-features --lib compare_inventory -- --ignored --nocapture
```

# Overlay performance and validation parity

Run the ignored integration test from the workspace root with the default Cargo target and release profile.

```powershell
cargo test -p hoi4skill-core --release --test overlay_perf -- --ignored --nocapture
```

The fixture has 512 groups in Game and ParentMod and 80 in ProjectMod. Each group has a focus tree, ideas, a sprite file and English localisation. Three additional project trees each contain 3,600 focuses and exceed 512 KiB. There are 2,371 virtual files, 71,040 localisation keys and 4,736 sprites. Data generation, heap sampling and result destruction are outside the timers. The changed file grows from 32 to 33 focuses.

The table records medians of three separate processes on the same Windows host with 12 logical CPUs. Other builds can affect wall times. Cold build means an empty snapshot cache with bytes already in memory. Full validation uses strict ProjectCheck on project files. The index and audit APIs consume the entire effective tree. Heap numbers use the core's conservative allocation estimates in MiB, counted once per snapshot. These are distinct from process working set and from peak temporary allocations.

The compatibility accessor is measured separately because existing desktop callers request an owned flat GameIndex immediately after updating. The original API has no targeted validation operation.

| Wave | Build ms | Update ms | index() ms | Full ms | Target ms | ModIndex ms | Loc ms | Gfx ms | Logic ms | Snapshot MiB | With flat index MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 (5fc2fb8f) | 601.373 | 269.322 | 0.000 | 617.591 | — | 673.710 | 718.465 | 155.303 | 521.307 | 91.899 | 91.899 |
| 1 | 91.437 | 25.376 | 67.616 | 257.31 | 1.081 | 212.664 | 343.757 | 45.439 | 191.839 | 18.78 | 64.876 |
| 2 | 126.025 | 28.039 | 78.182 | 307.164 | 0.777 | 365.099 | 438.211 | 67.241 | 276.138 | 18.78 | 64.876 |
| 3 | 106.622 | 26.45 | 55.988 | 285.565 | 0.758 | 152.781 | 211.915 | 33.903 | 139.372 | 18.78 | 64.876 |

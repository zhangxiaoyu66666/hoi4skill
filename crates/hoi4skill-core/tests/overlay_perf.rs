//! cargo test -p hoi4skill-core --release --test overlay_perf -- --ignored --nocapture
use hoi4skill_core::*;
use std::{fmt::Write, hint::black_box, path::PathBuf, time::Instant};

const EDIT: &str = "common/national_focus/project_0.txt";

fn focus(group: &str, count: usize) -> String {
    let mut s = format!("focus_tree = {{\n id = tree_{group}\n");
    for i in 0..count {
        writeln!(s, " focus = {{\n  id = f_{group}_{i}\n  icon = GFX_goal_base_0_0\n  x = {i}\n  y = 1\n  cost = 10\n  completion_reward = {{\n   add_political_power = 50\n  }}\n }}").unwrap();
    }
    s + "}\n"
}

fn seed() -> EngineResult<MemorySourceOverlay> {
    use SourceLayer::*;
    let mut tree = MemorySourceOverlay::new();
    for (prefix, groups) in [("base", 512), ("project", 80)] {
        for n in 0..groups {
            let layer = if prefix == "project" {
                ProjectMod
            } else if n < 400 {
                Game
            } else {
                ParentMod
            };
            let group = format!("{prefix}_{n}");
            let mut loc = String::from("\u{feff}l_english:\n");
            let mut gfx = String::from("spriteTypes = {\n");
            let mut ideas = String::from("ideas = {\n country = {\n");
            for i in 0..52 {
                writeln!(loc," f_{group}_{i}:0 \"National focus {group} {i}\"\n f_{group}_{i}_desc:0 \"Description for {group} {i}\"").unwrap();
            }
            for i in 0..8 {
                writeln!(loc," idea_{group}_{i}:0 \"Idea {group} {i}\"\n idea_{group}_{i}_desc:0 \"Idea description {group} {i}\"").unwrap();
                writeln!(gfx," spriteType = {{\n  name = \"GFX_goal_{group}_{i}\"\n  texturefile = \"gfx/interface/goals/{group}_{i}.dds\"\n }}").unwrap();
                writeln!(ideas,"  idea_{group}_{i} = {{\n   modifier = {{\n    political_power_gain = 0.1\n   }}\n  }}").unwrap();
            }
            tree.insert_text(
                layer,
                format!("localisation/english/{group}_l_english.yml"),
                loc,
            )?;
            tree.insert_text(layer, format!("interface/{group}.gfx"), gfx + "}\n")?;
            tree.insert_text(
                layer,
                format!("common/ideas/{group}.txt"),
                ideas + " }\n}\n",
            )?;
            tree.insert_text(
                layer,
                format!("common/national_focus/{group}.txt"),
                focus(&group, 32),
            )?;
        }
    }
    for n in 0..3 {
        let big = focus(&format!("large_{n}"), 3600);
        assert!(big.len() >= 512 * 1024);
        tree.insert_text(
            ProjectMod,
            format!("common/national_focus/large_{n}.txt"),
            big,
        )?;
    }
    Ok(tree)
}

fn time<T>(name: &str, f: impl FnOnce() -> EngineResult<T>) -> EngineResult<T> {
    let start = Instant::now();
    let out = black_box(f()?);
    println!(
        "perf {name} {:.3} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );
    Ok(out)
}

#[test]
#[ignore = "large deterministic overlay, run in release mode"]
fn overlay_perf() -> EngineResult<()> {
    let mut source = seed()?;
    let cancel = &NeverCancel;
    let targets = [PathBuf::from(EDIT)];
    let options = ValidationOptions {
        strict_code_index: true,
    };
    let purpose = ValidationPurpose::ProjectCheck;
    println!(
        "perf threads {} files {}",
        rayon::current_num_threads(),
        source.files(cancel)?.len()
    );
    let snap = time("build", || {
        IndexSnapshot::build(&source, GameIndexProfile::Full, cancel)
    })?;
    println!(
        "perf heap {:.3} MiB",
        snap.estimated_heap_bytes() as f64 / 1048576.
    );
    source.insert_text(SourceLayer::ProjectMod, EDIT, focus("project_0", 33))?;
    let edited = time("updated", || snap.updated(&source, &targets, cancel))?;
    // Cold target: no prior export or full validation in this generation.
    time("targets", || {
        validate_overlay_targets(&source, &edited, &targets, options, purpose, cancel)
    })?;
    let index = time("index", || Ok(edited.index()))?;
    assert!(index.focus_ids.contains("f_project_0_32"));
    assert!(index.localisation_entries.len() >= 50000 && index.sprites.len() >= 4096);
    println!(
        "perf materialized_heap {:.3} MiB",
        edited.estimated_heap_bytes() as f64 / 1048576.
    );
    let report = time("validate", || {
        validate_overlay(&source, &index, options, purpose, cancel)
    })?;
    println!(
        "perf errors {} warnings {}",
        report.errors.len(),
        report.warnings.len()
    );
    time("mod_index", || build_mod_index_overlay(&source, cancel))?;
    time("loc", || loc_audit_overlay(&source, false, &[], cancel))?;
    time("gfx", || gfx_audit_overlay(&source, false, &[], cancel))?;
    time("logic", || audit_logic_overlay(&source, cancel))?;
    Ok(())
}

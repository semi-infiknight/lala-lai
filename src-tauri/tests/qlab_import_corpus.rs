//! Corpus test — import a directory of real, publicly shared QLab workspaces.
//!
//! Opt-in: the files are NOT committed (they belong to their authors). Point
//! the env var at a directory of `.qlab4` / `.qlab5` files, e.g. samples
//! collected from public GitHub repos:
//!
//! ```text
//! LALA_LAI_QLAB_CORPUS=/tmp/qlab-corpus/files \
//!     cargo test --test qlab_import_corpus -- --ignored --nocapture
//! ```
//!
//! Every file must import without error, load into a `Workspace` with every
//! cue intact, and produce a report. Per-file stats are printed so a run can
//! be eyeballed for mapping regressions (cue counts, notes, missing media).

mod common;

use std::path::PathBuf;

use lala_lai_lib::show::Workspace;

fn corpus_files() -> Vec<PathBuf> {
    let dir = std::env::var_os("LALA_LAI_QLAB_CORPUS")
        .expect("set LALA_LAI_QLAB_CORPUS to a dir of .qlab4/.qlab5 files");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("qlab4") || e.eq_ignore_ascii_case("qlab5"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no .qlab4/.qlab5 files in {dir:?}");
    files
}

fn count(cues: &[Box<dyn lala_lai_lib::cue::traits::Cue>]) -> usize {
    cues.iter().map(|c| 1 + c.child_cues().map(count).unwrap_or(0)).sum()
}

fn walk(value: &serde_json::Value, visit: &mut dyn FnMut(&serde_json::Value)) {
    match value {
        serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, visit)),
        serde_json::Value::Object(map) => {
            if map.contains_key("cue_type") {
                visit(value);
            }
            for key in ["cues", "children"] {
                if let Some(nested) = map.get(key) {
                    walk(nested, visit);
                }
            }
        }
        _ => {}
    }
}

#[test]
#[ignore = "needs LALA_LAI_QLAB_CORPUS pointing at a directory of real .qlab4/.qlab5 files"]
fn every_corpus_workspace_imports_and_loads() {
    let files = corpus_files();
    let registry = common::full_registry();
    let mut failures = Vec::new();
    let mut total_cues = 0usize;

    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (json, report) = lala_lai_lib::qlab_import::import_workspace(path)?;
            let workspace = Workspace::from_json_str(&json, path.parent(), &registry)?;
            let loaded: usize = workspace.cue_lists.iter().map(|l| count(&l.cues)).sum();
            Ok::<_, anyhow::Error>((report, loaded))
        }));
        match result {
            Ok(Ok((report, loaded))) => {
                total_cues += report.cue_count;
                let notes: Vec<&str> = report.cues.iter().filter_map(|c| c.note.as_deref()).collect();
                println!(
                    "OK   {name}: lists={} cues={} loaded={} attention={} media_missing={} notes={}",
                    report.cue_list_count,
                    report.cue_count,
                    loaded,
                    report.needs_attention,
                    report.media_missing.len(),
                    if notes.is_empty() { "-".to_string() } else { notes.join(" | ") },
                );
                assert_eq!(loaded, report.cue_count, "{name}: loader must not skip an imported cue");
            }
            Ok(Err(e)) => {
                failures.push(format!("{name}: {e:#}"));
                println!("FAIL {name}: {e:#}");
            }
            Err(_) => {
                failures.push(format!("{name}: panicked"));
                println!("PANIC {name}");
            }
        }
    }

    println!("\n{} files, {} cues total", files.len(), total_cues);
    assert!(
        failures.is_empty(),
        "{} of {} files failed:\n{}",
        failures.len(),
        files.len(),
        failures.join("\n")
    );
}

#[test]
#[ignore = "needs LALA_LAI_QLAB_CORPUS pointing at a directory of real .qlab4/.qlab5 files"]
fn corpus_reports_no_unmapped_cue_types() {
    // Every cue in every file should map to a known Lala Lai cue type; the
    // report flags anything it could not represent faithfully with a note.
    let files = corpus_files();
    let mut flagged: Vec<String> = Vec::new();
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let Ok((json, report)) = lala_lai_lib::qlab_import::import_workspace(path) else {
            continue;
        };
        let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
        walk(&doc["cue_lists"], &mut |cue| {
            let t = cue["cue_type"].as_str().unwrap_or("?");
            if t == "unknown" || t == "placeholder" {
                flagged.push(format!(
                    "{name}: cue {} ({}) mapped to {t}",
                    cue["id"].as_str().unwrap_or("?"),
                    cue["name"].as_str().unwrap_or("?"),
                ));
            }
        });
        for c in &report.cues {
            if let Some(n) = &c.note {
                flagged.push(format!(
                    "{name}: [{}] {} ({}) — {n}",
                    c.qlab_class, c.cue_name, c.lala_lai_type
                ));
            }
        }
    }
    for f in &flagged {
        println!("NOTE {f}");
    }
    // Notes are expected for genuinely unsupported things (Script cues arrive
    // disarmed etc.), so this test only fails on hard "unknown" mappings.
    let hard: Vec<&String> = flagged.iter().filter(|f| f.contains("mapped to unknown") || f.contains("mapped to placeholder")).collect();
    assert!(hard.is_empty(), "{} hard-unmapped cues:\n{}", hard.len(), hard.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}

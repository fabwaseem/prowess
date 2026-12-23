// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Operations with a target in PERFORMANCE.md. Run with `cargo bench`.

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use prowess_agents::Environment;
use prowess_engine::{Catalog, Engine, LockEntry, Lockfile, ScopeContext};
use prowess_source::Candidate;
use std::fs;
use std::hint::black_box;
use std::path::Path;

fn skill(name: &str) -> String {
    let text = "Read the file, then change what was asked for.\n".repeat(60);
    format!("---\nname: {name}\ndescription: Handles {name}. Use for {name}.\n---\n{text}")
}

/// A project with `count` installed skills of three files each.
fn project(root: &Path, count: usize) -> ScopeContext {
    let base = root.join("project");
    let mut lock = Lockfile::default();
    for i in 0..count {
        let name = format!("skill-{i:05}");
        let dir = base.join(".claude/skills").join(&name);
        fs::create_dir_all(dir.join("scripts")).expect("create");
        fs::write(dir.join("SKILL.md"), skill(&name)).expect("write");
        fs::write(dir.join("scripts/run.py"), "print('hello')\n".repeat(50)).expect("write");
        fs::write(dir.join("LICENSE"), "MIT\n".repeat(200)).expect("write");
        let entry = LockEntry {
            source: "github:owner/repo".into(),
            path: format!("skills/{name}"),
            requested: None,
            revision: Some("a".repeat(40)),
            version: None,
            checksum: format!("sha256:{}", "0".repeat(64)),
            agents: vec!["claude-code".into()],
            targets: vec![".claude/skills".into()],
            name: name.clone(),
            ..LockEntry::default()
        };
        lock.skills.insert(name, entry);
    }
    fs::write(base.join("prowess.lock"), lock.render()).expect("write");
    let env = Environment {
        home: root.join("home"),
        ..Environment::default()
    };
    Engine::new(root.join("state"), env)
        .project(&base)
        .expect("open")
}

fn benches(c: &mut Criterion) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let context = project(dir.path(), 1_000);
    c.bench_function("list 1,000 skills", |b| {
        b.iter(|| black_box(context.inventory()))
    });
    c.bench_function("status 1,000 skills, 3,000 files", |b| {
        b.iter(|| black_box(context.status()))
    });
    let (_, files) = context.installed_files("skill-00500").expect("read");
    c.bench_function("audit one skill", |b| {
        b.iter(|| prowess_audit::audit(black_box(&files)))
    });
    c.bench_function("checksum one skill", |b| {
        b.iter_batched(
            || files.clone(),
            |files| files.checksum(),
            BatchSize::SmallInput,
        );
    });

    let candidates: Vec<Candidate> = (0..10_000)
        .map(|i| Candidate {
            path: format!("skills/s{i}"),
            parsed: Ok((
                format!("topic{}-tool{}", i % 97, i),
                format!(
                    "Works with format{} and service{}. Use when testing.",
                    i % 53,
                    i % 211
                ),
            )),
            hidden: false,
            also_at: Vec::new(),
        })
        .collect();
    let mut catalog = Catalog::open(&dir.path().join("catalog.db")).expect("open");
    let all: Vec<&Candidate> = candidates.iter().collect();
    catalog.put("github:owner/repo", "1", &all).expect("fill");
    c.bench_function("search 10,000 skills, narrow", |b| {
        b.iter(|| black_box(catalog.search("format7 service12", 20)));
    });
    c.bench_function("search 10,000 skills, every row matches", |b| {
        b.iter(|| black_box(catalog.search("testing", 20)));
    });
}

criterion_group! {
    name = engine;
    config = Criterion::default().sample_size(20).measurement_time(std::time::Duration::from_secs(4));
    targets = benches
}
criterion_main!(engine);

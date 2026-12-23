// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Runs the real `git` against repositories created in a temporary folder.

#![allow(clippy::unwrap_used, reason = "a panic is how a test fails")]

use prowess_core::FileSetError;
use prowess_source::{Git, Origin, Requested, Snapshot, SourceError};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

struct Repo {
    dir: tempfile::TempDir,
    git: Git,
}

fn git(dir: &Path, args: &[&str], input: Option<&str>) -> String {
    use std::io::Write;
    let mut child = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t.invalid",
            "-c",
            "core.autocrlf=false",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.unwrap_or("").as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

impl Repo {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("up")).unwrap();
        let repo = Self {
            git: Git::new(dir.path().join("cache")),
            dir,
        };
        repo.up(&["init", "-q", "-b", "main"]);
        repo.commit(files);
        repo
    }

    fn up(&self, args: &[&str]) -> String {
        git(&self.dir.path().join("up"), args, None)
    }

    fn commit(&self, files: &[(&str, &str)]) -> String {
        for (path, body) in files {
            let path = self.dir.path().join("up").join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        }
        self.up(&["add", "-A"]);
        self.up(&["commit", "-qm", "x"]);
        self.up(&["rev-parse", "HEAD"])
    }

    /// Adds an index entry that Windows could not create as a file.
    fn commit_raw(&self, mode: &str, path: &str, content: &str) -> String {
        let up = self.dir.path().join("up");
        let oid = git(&up, &["hash-object", "-w", "--stdin"], Some(content));
        self.up(&[
            "-c",
            "core.protectNTFS=false",
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("{mode},{oid},{path}"),
        ]);
        self.up(&["commit", "-qm", "raw"]);
        self.up(&["rev-parse", "HEAD"])
    }

    fn url(&self) -> String {
        let path = self
            .dir
            .path()
            .join("up")
            .display()
            .to_string()
            .replace('\\', "/");
        format!("file:///{}", path.trim_start_matches('/'))
    }

    fn open(&self, requested: &str) -> Result<Snapshot, SourceError> {
        let requested = if requested.is_empty() {
            Requested::Default
        } else {
            Requested::parse(requested).unwrap()
        };
        let revision = self
            .git
            .refs_for(&self.url(), std::iter::once(&requested))?
            .resolve(&requested)?
            .revision;
        let origin = Origin::Git {
            url: self.url(),
            shorthand: None,
        };
        Snapshot::open(&self.git, &origin, Some(&revision))
    }
}

fn skill(name: &str) -> String {
    format!("---\nname: {name}\ndescription: d\n---\nbody\n")
}

#[test]
fn finds_and_loads_skills() {
    let (a, b) = (skill("a"), skill("b"));
    let repo = Repo::new(&[
        ("README.md", "x"),
        ("skills/a/SKILL.md", &a),
        ("skills/a/scripts/run.sh", "echo\r\n"),
        ("skills/a/examples/inner/SKILL.md", &b),
        ("plugins/p/skills/a/SKILL.md", &a),
        ("plugins/p/skills/a/scripts/run.sh", "echo\r\n"),
        ("plugins/p/skills/a/examples/inner/SKILL.md", &b),
        (".claude/skills/dev/SKILL.md", &skill("dev")),
        ("skills/broken/SKILL.md", "no frontmatter"),
        ("node_modules/m/SKILL.md", &b),
    ]);
    let snapshot = repo.open("").unwrap();
    let seen: Vec<_> = snapshot
        .candidates
        .iter()
        .map(|c| (c.path.as_str(), c.name(), c.hidden, c.also_at.len()))
        .collect();
    assert_eq!(
        seen,
        [
            (".claude/skills/dev", Some("dev"), true, 0),
            ("plugins/p/skills/a", Some("a"), false, 1),
            ("skills/broken", None, false, 0),
        ]
    );
    let files = snapshot.load("skills/a").unwrap();
    assert_eq!(files.len(), 3);
    assert_eq!(
        files.get("scripts/run.sh").unwrap().bytes,
        b"echo\r\n",
        "bytes must be exact"
    );
    assert!(matches!(
        snapshot.load("skills"),
        Err(SourceError::NoSkillAt(_))
    ));
}

#[test]
fn versions_resolve_and_old_commits_stay_available() {
    let repo = Repo::new(&[("SKILL.md", &skill("a"))]);
    repo.up(&["tag", "-a", "v1.0.0", "-m", "x"]);
    let first = repo.up(&["rev-parse", "HEAD"]);
    let second = repo.commit(&[("new.txt", "x")]);
    repo.up(&["tag", "v1.1.0"]);
    assert_eq!(repo.open("v1.0.0").unwrap().revision, Some(first.clone()));
    assert_eq!(repo.open("^1").unwrap().revision, Some(second));
    assert_eq!(repo.open(&first).unwrap().load("").unwrap().len(), 1);
    assert!(matches!(
        repo.open("nope"),
        Err(SourceError::NoSuchRef { .. })
    ));
}

#[test]
fn tells_what_changed_in_a_skill() {
    let repo = Repo::new(&[("s/SKILL.md", &skill("s"))]);
    let first = repo.up(&["rev-parse", "HEAD"]);
    repo.commit(&[("s/a.txt", "x")]);
    repo.up(&["commit", "--amend", "-m", "Explain tables"]);
    repo.commit(&[("other/b.txt", "x")]);
    repo.up(&["commit", "--amend", "-m", "Not in it"]);
    let last = repo.up(&["rev-parse", "HEAD"]);
    let titles = |from: &str, to: &str, path| {
        let titles = repo.git.titles(&repo.url(), from, to, path, 9);
        titles.unwrap()
    };
    assert_eq!(titles(&first, &last, "s"), ["Explain tables"]);
    assert_eq!(titles(&first, &last, ""), ["Not in it", "Explain tables"]);
    assert_eq!(titles(&last, &first, "s"), Vec::<String>::new());
    assert_eq!(titles(&"0".repeat(40), &last, "s"), Vec::<String>::new());
}

#[test]
fn links_are_followed_only_inside_the_skill() {
    let repo = Repo::new(&[
        ("s/SKILL.md", &skill("s")),
        ("s/docs/a.md", "A"),
        ("secret", "S"),
    ]);
    repo.commit_raw("120000", "s/link.md", "docs/../docs/a.md");
    let files = repo.open("").unwrap().load("s").unwrap();
    assert_eq!(files.get("link.md").unwrap().bytes, b"A");
    for target in ["../secret", "/etc/passwd", "docs", "missing"] {
        repo.commit_raw("120000", "s/link.md", target);
        assert!(
            matches!(
                repo.open("").unwrap().load("s"),
                Err(SourceError::Files(FileSetError::UnsafeLink { .. }))
            ),
            "{target}"
        );
    }
}

#[test]
fn unsafe_names_and_collisions_are_refused() {
    for path in ["s/con.txt", "s/a:b", "s/skill.MD"] {
        let repo = Repo::new(&[("s/SKILL.md", &skill("s"))]);
        repo.commit_raw("100644", path, "x");
        assert!(repo.open("").unwrap().load("s").is_err(), "{path}");
    }
}

#[test]
fn a_missing_repository_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let error = Git::new(dir.path().join("c"))
        .remote_refs("file:///no/such/repo")
        .unwrap_err();
    assert!(matches!(error, SourceError::Git { .. }), "{error}");
}

#[test]
fn local_folders() {
    let dir = tempfile::tempdir().unwrap();
    let one = dir.path().join("skills/one");
    fs::create_dir_all(&one).unwrap();
    fs::write(one.join("SKILL.md"), skill("one")).unwrap();
    let git = Git::new(dir.path().join("cache"));
    for (root, path) in [(dir.path().to_path_buf(), "skills/one"), (one, "")] {
        let snapshot = Snapshot::open(&git, &Origin::Local(root), None).unwrap();
        assert_eq!(snapshot.candidates.len(), 1);
        assert_eq!(snapshot.candidates[0].path, path);
        assert_eq!(snapshot.load(path).unwrap().len(), 1);
    }
}

#[test]
fn archives_on_this_computer() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("two.skill");
    let mut writer = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    for (path, content) in [
        ("two/a/SKILL.md", skill("a")),
        ("two/a/run.py", "print(1)".into()),
        ("two/b/SKILL.md", skill("b")),
        ("two/README.md", "not a skill".into()),
    ] {
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file(path, options).unwrap();
        std::io::Write::write_all(&mut writer, content.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
    let git = Git::new(dir.path().join("cache"));
    let origin = Origin::Local(file.clone());
    assert!(origin.is_archive());
    let snapshot = Snapshot::open(&git, &origin, None).unwrap();
    let paths: Vec<_> = snapshot
        .candidates
        .iter()
        .map(|c| c.path.as_str())
        .collect();
    assert_eq!(paths, ["two/a", "two/b"]);
    assert_eq!(snapshot.load("two/a").unwrap().len(), 2);
    assert!(snapshot.load("two/c").is_err());

    fs::write(&file, "no archive").unwrap();
    let error = Snapshot::open(&git, &origin, None).unwrap_err();
    assert!(error.to_string().contains("two.skill"), "{error}");
}

#[test]
fn downloads_only_what_is_needed() {
    let repo = Repo::new(&[
        ("skills/a/SKILL.md", "---\nname: a\ndescription: d\n---\n"),
        ("skills/a/run.py", "print(1)"),
        ("huge.bin", "not needed"),
    ]);
    // Off by default for plain repositories; hosting services turn it on.
    repo.up(&["config", "uploadpack.allowFilter", "true"]);
    let revision = repo.up(&["rev-parse", "HEAD"]);
    let huge = repo.up(&["rev-parse", "HEAD:huge.bin"]);
    let script = repo.up(&["rev-parse", "HEAD:skills/a/run.py"]);

    let cache = repo.dir.path().join("cache");
    let has = |oid: &str| {
        let bare = fs::read_dir(&cache)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.is_dir())
            .unwrap();
        let out = Command::new("git")
            .env("GIT_NO_LAZY_FETCH", "1")
            .arg("--git-dir")
            .arg(bare)
            .args(["cat-file", "-e", oid])
            .output()
            .unwrap();
        out.status.success()
    };
    let origin = Origin::from_id(&format!("git:{}", repo.url()), Path::new("")).unwrap();
    let snapshot = Snapshot::open(&repo.git, &origin, Some(&revision)).unwrap();
    assert!(!has(&script) && !has(&huge));
    assert_eq!(snapshot.load("skills/a").unwrap().len(), 2);
    assert!(has(&script) && !has(&huge));

    // Everything needed is now here, so the source may disappear.
    fs::rename(repo.dir.path().join("up"), repo.dir.path().join("gone")).unwrap();
    let snapshot = Snapshot::open(&repo.git, &origin, Some(&revision)).unwrap();
    assert_eq!(snapshot.load("skills/a").unwrap().len(), 2);
}

#[test]
fn several_commits_of_one_repository_at_once() {
    let repo = Repo::new(&[("SKILL.md", "---\nname: a\ndescription: d0\n---\n")]);
    let mut commits = vec![repo.up(&["rev-parse", "HEAD"])];
    for i in 1..6 {
        let text = format!("---\nname: a\ndescription: d{i}\n---\n");
        commits.push(repo.commit(&[("SKILL.md", &text)]));
    }
    let origin = Origin::from_id(&format!("git:{}", repo.url()), Path::new("")).unwrap();
    let open = |commit: &str| Snapshot::open(&repo.git, &origin, Some(commit)).unwrap();
    open(&commits[0]);
    // Rewriting the settings would get in the way of those who read them.
    let settings = || {
        let cache = fs::read_dir(repo.dir.path().join("cache")).unwrap();
        let mut found = cache.map(|entry| entry.unwrap().path().join("config"));
        let file = found.find(|path| path.is_file()).unwrap();
        fs::metadata(file).unwrap().modified().unwrap()
    };
    let before = settings();
    std::thread::scope(|scope| {
        for (i, commit) in commits.iter().enumerate() {
            let (git, origin) = (&repo.git, &origin);
            scope.spawn(move || {
                let snapshot = Snapshot::open(git, origin, Some(commit)).unwrap();
                let wanted = format!("d{i}");
                assert_eq!(snapshot.candidates[0].description(), Some(wanted.as_str()));
            });
        }
    });
    assert_eq!(settings(), before);
}

#[test]
fn a_skill_with_too_many_files_is_refused_before_it_is_downloaded() {
    let names: Vec<String> = (0..10_001).map(|i| format!("big/{i}.txt")).collect();
    let mut files: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "x")).collect();
    files.push(("big/SKILL.md", "---\nname: big\ndescription: d\n---\n"));
    files.push(("small/SKILL.md", "---\nname: small\ndescription: d\n---\n"));
    files.push(("small/more.txt", "more"));
    let repo = Repo::new(&files);
    repo.up(&["config", "uploadpack.allowFilter", "true"]);
    let snapshot = repo.open("").unwrap();
    snapshot.prefetch(["big", "small", "nope"]).unwrap();

    // What was not downloaded can no longer be read once the source is gone.
    fs::rename(repo.dir.path().join("up"), repo.dir.path().join("gone")).unwrap();
    assert_eq!(snapshot.load("small").unwrap().len(), 2);
    assert!(matches!(
        snapshot.load("big"),
        Err(SourceError::Files(FileSetError::TooManyFiles(_)))
    ));
}

#[test]
fn local_copies_are_used_instead_of_downloading() {
    let repo = Repo::new(&[
        ("a/SKILL.md", "---\nname: a\ndescription: d\n---\n"),
        ("a/same.txt", "same\r\n"),
        ("a/unix.txt", "unix\n"),
    ]);
    repo.up(&["config", "uploadpack.allowFilter", "true"]);
    let snapshot = repo.open("").unwrap();
    let mine = fs::canonicalize(repo.dir.path())
        .unwrap()
        .join("mine é.txt");
    fs::write(&mine, "same\r\n").unwrap();
    let windows = repo.dir.path().join("windows.txt");
    fs::write(&windows, "unix\r\n").unwrap();
    snapshot.seed(&[mine, windows]).unwrap();

    fs::rename(repo.dir.path().join("up"), repo.dir.path().join("gone")).unwrap();
    assert_eq!(snapshot.load("a").unwrap().len(), 3);
}

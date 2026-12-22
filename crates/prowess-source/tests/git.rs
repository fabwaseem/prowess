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
            .remote_refs(&self.url())?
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

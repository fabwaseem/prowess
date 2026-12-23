# Performance

## Targets

Set before measuring. "Reference machine" is whatever is recorded with the results, not a promise for other hardware.

| Operation | Target |
|---|---|
| `prowess --version` | < 100 ms |
| `list`, 1,000 skills | < 100 ms |
| `validate`, typical skill | < 50 ms |
| `search`, cached catalogue of 10,000 skills | < 50 ms |
| `info` on one installed skill | < 20 ms engine time |
| Background memory | None: there is no daemon |

`list` reads the lockfile and directory names only. `status` hashes content and is allowed to cost more.

## Results

2026-12-22, version 0.1.0, release build. AMD Ryzen 7 9800X3D, 64 GB, SSD, Windows 11 x64.

### Work alone (`cargo bench -p prowess-engine`)

| Operation | Median | Target | |
|---|---|---|---|
| List 1,000 skills | 6.9 ms | | |
| Status, 1,000 skills with 3,000 files | 151 ms | none | |
| Audit one skill, rules already loaded | 0.06 ms | | |
| Checksum one skill | 0.004 ms | | |
| Search 10,000 skills, few matches | 0.17 ms | < 50 ms | met |
| Search 10,000 skills, every row matches | 3.5 ms | < 50 ms | met |

### Whole commands (`scripts/bench-cli.sh`)

Median of 21 runs from Git Bash, where starting any program at all takes 50 ms. These figures include that.

| Command | Median | Target | |
|---|---|---|---|
| `/usr/bin/true`, for comparison | 50 ms | | |
| `--version` | 49 ms | < 100 ms | met |
| `list`, 1,000 skills | 83 ms | < 100 ms | met |
| `validate`, one skill | 63 ms | < 50 ms | missed as measured; about 13 ms without the start-up cost |
| `info`, one of 1,000 skills | 113 ms | engine time only | not measured separately |
| `status`, 1,000 skills | 165 ms | none | |
| `install`, 1,000 skills at once | 7.2 s | none | One run |

### The app

2026-12-23, version 0.6.2, on the same computer: 7 skills with 2,100 files, one of them with 1,631, and 38 plugins with 8,500 files. All files were in the system's memory already; right after a start of the computer the old way took many seconds.

| What | Before | Now |
|---|---|---|
| The list of skills | 339 ms | 24 ms |
| Safety check of all skills | 755 ms | 9 ms |
| Safety check of all plugins | 744 ms | 57 ms |
| Health | 332 ms | 40 ms |
| Opening the skill with 1,631 files | 682 ms | 9 ms |

*Now* is with nothing changed since the last look. From the start of the program until everything is shown takes 0.5 to 1.6 s (three runs with a smaller home), most of it for the web view.

### Network

First look at `anthropics/skills`, a 4 MB repository, over a slow connection. One run each.

| | Time | Downloaded |
|---|---|---|
| Whole commit, the first design | 45 s | 4 MB |
| File list and `SKILL.md` files only, now | 4.8 s | under 0.2 MB |

`adopt --dry-run` for 55 skills from six repositories, including a search of the last 100 commits, took 79 s the first time and about 15 s after that. Three things made the difference:

- Files that are already installed are not downloaded again, also when an installer changed their line ends. One skill has 1,631 files; without this the first run took 241 s.
- The newest commit is fetched directly. Listing all branches of one repository first took more than a minute.
- A skill over the size limits is refused before its files are downloaded.

These figures come from one computer on a slow connection and vary from run to run.

Not measured: other hardware, Linux and macOS timings, memory use.

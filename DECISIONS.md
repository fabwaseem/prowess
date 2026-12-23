# Decisions

Newest last. Changing one means adding an entry that replaces it.

| ID | Decision | Why | Cost |
|---|---|---|---|
| D-001 | Use the Agent Skills format unchanged | Every target agent reads it | No place for our own metadata in `SKILL.md` |
| D-002 | Never modify a skill's files | The installed copy can be compared with its source | Provenance lives only in the lockfile |
| D-003 | Six crates, split at real boundaries | Sixteen would add ceremony without isolation | Some may split later |
| D-004 | Run the user's `git`; read objects, never check out | Reuses credentials; avoids filters, hooks and symlinks | Needs `git` installed |
| D-005 | Synchronous engine with bounded threads in Phase 1 | Work is subprocesses and disk; an async runtime adds build and start-up cost for no gain yet | Revisit with HTTP in Phase 5 |
| D-006 | Lockfile is the truth; SQLite is a disposable index | One answer after a crash | History is not queryable with SQL |
| D-007 | `rusqlite` locally instead of SQLx | One process, one file, synchronous. SQLx stays the candidate for the registry server | Differs from the brief |
| D-008 | Copies, not symlinks | Windows needs extra rights for links, and each copy can be verified | More disk; placement keeps the count low |
| D-009 | Adopt Vercel's documented hash framing, without its exclusions | Tested algorithm with public vectors; covers `metadata.json` | Hashes differ when that file exists |
| D-010 | Default to the default branch, pinned to a commit | Many skill repositories have no useful tags | `update` follows a moving branch |
| D-011 | No manifest in Phase 1; the lockfile records what was requested | A manifest is only worth it with dependencies | Phase 3 adds one |
| D-012 | Block installs only on Critical | High false-positive rates teach people to click through | High findings rely on the reader |
| D-013 | MIT; replaced by D-046 | Simple, well known, and open to everyone | Anyone may copy the code, also into a competing or closed product |
| D-014 | The name is Prowess; the working name was SkillForge | SkillForge is taken on crates.io and by an established GitHub project. Prowess was free on crates.io, npm and PyPI on 2026-12-22 | Trademarks and domains are unchecked, and nothing is reserved yet |
| D-015 | No telemetry | Trust matters more than usage numbers | We rely on issues for feedback |
| D-016 | Installs always name a source | Removes dependency confusion as a class | No `install react` shortcut |
| D-017 | No `--link` option; D-008 stays | A linked copy cannot be verified, backed up or rolled back on its own, and `git` turns links into text files on many Windows setups. Placement already needs only one or two copies | Editing a skill in one place means running `install` again |
| D-018 | Required skills go under `metadata` in `SKILL.md`, as `prowess-requires` | The format allows such keys and other tools ignore them; a second file could get lost | Our own key until there is a common one |
| D-019 | One version per skill, newest that suits everyone, no search through older versions | A folder can hold one version; the result is predictable and conflicts are easy to explain | Some solvable cases have to be solved by hand |
| D-020 | Policies are checked one by one, never merged | There is no merge rule that a project could abuse | The same problem can be reported twice |
| D-021 | `ureq` for HTTPS, and `web:` in front of a host | Synchronous, like the rest (D-005), so no Tokio or Reqwest. The prefix keeps a website from being mistaken for a git address | Two more permissive licences among the libraries: ISC and CDLA-Permissive-2.0 |
| D-022 | The desktop app is a Cargo workspace of its own, with its own types for the window | The command line stays free of Tauri, and changes in the engine do not reach the screens unnoticed | Two lockfiles to keep up to date |
| D-023 | An agent can only suggest through MCP. Accepting is a command or a button, not a tool | Phase 7 asks that no agent installs without a person approving that plan. A tool that takes a plan ID would leave the approval to the agent | One more step for the person |
| D-024 | The MCP protocol is written by hand, about 200 lines | Only tools are needed. The official Rust library is built on Tokio, which D-005 avoids | New protocol versions have to be followed by hand |
| D-025 | Desktop packages are `-setup.exe`, `.dmg` and `.deb`; no AppImage | An AppImage contains LGPL libraries of the system | Other Linux systems build from source for now |
| D-026 | MPL-2.0 is accepted for the desktop app only | Five libraries under Tauri have it. They are used unchanged, and the licence list says where their source is | Changing one of them would mean publishing the change |
| D-027 | New versions of the app are downloaded by themselves but installed on request | Nobody should lose their place because of us, and an old version should not stay by accident | The app contacts GitHub once a day unless told not to |
| D-028 | Prowess keeps no list of MCP servers; the agents' own files are the truth | There is nothing to get out of step, and servers added by hand count too | No version or source is known for a server |
| D-029 | Those files are edited as text and read again before they are saved | Comments, order and other settings stay | Every format needs its own small writer |
| D-030 | Keys become environment variables wherever an agent can read them. The last ten changes keep the old entries in files that only the user can read | Settings files get shared and committed, but undo has to be possible | A key that was in plain text before is in such a record until ten changes later |
| D-031 | The list of skills is one file that a workflow makes. Which repositories there are comes from the sitemaps of skills.sh, counts from its pages, everything else from the repositories. A seventh of them is read again each day | Its interface needs an account and its robots.txt forbids `/api/`; the pages may be read, and its terms welcome caching. One file for everybody says nothing about who asks or what is searched | It breaks when those pages change. The old list then stays. Counts above 1,000 are rounded, except for the most installed |
| D-032 | A skill and a server belong together only if a file says so: same name, a program inside the skill, or a tool named in its instructions | Guesses would remove the wrong things | Some pairs are missed |
| D-033 | The app takes over skills by itself, but only if no file changes, there is no critical finding, and the project uses Prowess already | Nobody should have to press a button for each skill, and a list in Prowess's own folder harms nothing | It fetches from the sources that other tools wrote down, and from popular ones with the same name |
| D-034 | A version is released when CI passes on `main` with a version number that has no tag yet | No step to forget, and nothing is released that failed a test | Whoever can push to `main` can release |
| D-035 | Servers in `prowess.toml` have no entry in the lockfile | The line describes a server completely, and D-028 stays true | A package without a version can differ between people; `pin` in a policy forbids that |
| D-036 | Policies name a server by package or address, and call everything unusual a `command:` | An `allow` list must fail closed | Some harmless ways to start a package have to be allowed by their command |
| D-037 | A danger sign can be marked as safe only where it is shown. The mark is for one file with exactly this content | People stop reading warnings that they cannot settle. An update cannot hide behind an old mark | A harmless change to the file brings the sign back |
| D-038 | The app's packages contain the command line, and on Windows the installer has it add its own folder to the user's `Path` | People expect the command after installing. NSIS cuts off long lists of folders, so our own program changes it, and leaves every other entry as it is | A few megabytes more; on macOS the folder is not on the path |
| D-039 | Plugins are managed too, with each agent's own command, and Prowess shows what is inside before and compares after | People want one place for all that extends their agents. The agents keep records that others must not write | The agent must be installed; no undo; as slow as the agent |
| D-040 | Connectors are shown and linked, not managed | They live in an online account, and neither Claude nor ChatGPT has an interface for others to change them | One more click for the user |
| D-041 | The app gets the most installed skills first and all of them later | The full list has 12 MB compressed, which takes minutes on a slow line | Two files to keep in step |
| D-042 | Skills, MCP servers and plugins are equal: the same places in the sidebar, the same page to find them, and one Home for all | Prowess began with skills, and the rest looked like an addition to it | The names of some commands still come from that time: `install` is for skills |
| D-043 | MCP servers come from a list that a workflow makes each day, like skills. Stars count only if the publisher owns the repository | The registry cannot sort or filter and knows no popularity, and a file tells nobody what is searched. Anyone can point to a famous repository | A new server appears a day later; one without a repository of its publisher has no number |
| D-044 | The app goes by names, sizes and times of files, and reads a folder again only if one of these changed. The command line and every change read the files themselves | Thousands of files take long to read after a start of the computer | Whoever changes a file and puts back its size and time is not noticed by the app. `prowess status` and `prowess audit` do notice |
| D-045 | How each agent writes MCP servers is a row in a table, not code | 29 agents differ only in names, formats and switches. A new one needs a row and a test | Agents with really unusual files need code after all |
| D-046 | AGPL-3.0 replaces MIT (D-013) from 0.7.0 on | The author wants changed versions to stay open, also when they run as a service | Companies with a rule against the AGPL cannot use it. Copies up to 0.6.2 stay under MIT. Contributions are taken under the same licence |
| D-047 | An agent is there if its program, app or extension is, not because of its settings | Leftover folders filled the pages with agents nobody has | A program in an unusual place has to be turned on by hand |
| D-048 | After 0.7.0 the plan is versions with one subject each, not phases. No model providers, usage costs, chat history or registry of our own | The phases are mostly built. CC Switch does the first three very well, and a registry needs people who moderate it ([research](docs/research/FUTURE.md)) | People who want those need a second tool |
| D-049 | Prowess can start an MCP server, but only to test it, after a yes to the exact command, and with only the variables of its entry. It asks for lists and calls no tool. Agents cannot trigger it | Whether a server works, and which skills it brings, is written in no file. The full environment would hand every key to every server | A server that relies on a variable outside its entry fails here though it works in the agent; the message says so |
| D-050 | What a skill, server or plugin adds to the context is counted for each agent by what its documentation says it lists, 4 characters to a token. Where an agent does not say, the figure is "at most". A server that was never tested has no figure | Claude Code lists only tool names, Codex only names and folders of skills, others everything: one formula would be wrong for most. Exact counts need the tokenizer of each model | The table goes out of date when an agent changes; each row names its source. Servers inside plugins are not counted |
| D-051 | An agent can have no folder for skills. It is left out when skills are placed, and naming it for a skill is an error | Claude Desktop has MCP servers in a file and skills in the account. A list of agents for servers alone would be a second table | Everything that lists agents for skills has to ask `takes_skills` |

## Differences from the original brief

- Fewer crates (D-003), no Tokio, Reqwest, Axum, SQLx or Petgraph in Phase 1 (D-005, D-007). Each arrives with the feature that needs it.
- `--all` means every skill in the source. Every detected agent is already the default.
- Adapters are entries in one table, not separate packages. They differ only in data so far.

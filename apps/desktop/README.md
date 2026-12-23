# Prowess for the desktop

The same engine as the command line, in a window.

![Home: skills, MCP servers and plugins side by side, what needs attention, and what each agent has](../../docs/images/home.png)

```sh
npm ci
npm run tauri dev                  # run it
npm run tauri build -- --no-bundle # build it
npm test                           # test the screens
cd src-tauri && cargo test         # test what is behind them
```

You need Node 22 or newer, Rust, and [what Tauri needs](https://tauri.app/start/prerequisites/) on your system. To try it without touching your own skills, set `PROWESS_HOME` to an empty folder and open a test project.

## What it does

- Home shows skills, MCP servers and plugins side by side, and what needs you.
- Lists every skill, server and plugin with the agents that have it. A click on an empty ring gives a skill or server to one more.
- Finds new ones on three pages that work alike: search, topics, filters, sorting.
- Groups skills: updates, danger signs, changed on disk, disabled, from other tools, and by agent.
- Shows a skill's instructions, files, safety check and origin, also before it is installed.
- Shows line by line what an update changes, and undoes the newest change.
- Shows what agents ask for through `prowess mcp`, to read, install or dismiss.
- Starts a skill of your own, and installs skills from a folder.
- Opens a project, writes its `prowess.toml`, and installs what that file asks for.

It works like other desktop programs: right click for everything a skill can do, Ctrl or Shift click to choose several, panes that can be resized, and back and forward.

| Keys | |
|---|---|
| Ctrl K | Find a skill, server, plugin or page, or run a command |
| Ctrl F | Search the page |
| ↑ ↓, Space, Ctrl A, Delete | Move, choose, choose all, remove (asks first) |
| Ctrl 1 to 9, Alt ← → | Pages, back and forward |
| Ctrl B, F5, Esc | Sidebar, read again, close the details |

## How it looks

- Quiet greys, and colour only where it says something. Amber means one thing: an agent can use it, or press here. Light is light everywhere.
- A skill's icon comes from the words in its name; `src/topics.ts` has the list. A name that says nothing gets its letters.
- Colours are named in `src/styles/base.css`, for light and dark together. Text keeps a contrast of at least 4.5.
- On Windows 11 the frame is Mica, which the system draws. Elsewhere it is a plain colour.
- The typeface is Mona Sans, with JetBrains Mono for files and versions (both OFL). Icons are the free Hugeicons (MIT). All of them are part of the app, so nothing is loaded from the internet.

## How it is built

- The files next to `src-tauri/src/desk.rs` answer the window by calling the engine. No decision about skills, servers or plugins is made anywhere else in this folder.
- `src-tauri/src/view.rs` holds the types both sides share. `src/bindings.ts` is generated from it; after a change, run `cargo test` once with `UPDATE_BINDINGS=1`.
- `src/parts/DiscoverPage.tsx` is the frame of all three Discover pages. `useServerPlan.tsx` and `usePluginPlan.tsx` ask before a change, wherever it starts.
- Every change goes through a plan. The window gets the plan's number, and only the newest plan can be applied, once.
- The web view can call our own commands, and move, size and close its own window. Nothing else: no files, no shell, no network. Folders are chosen in a system dialog that Rust opens, or from the projects opened before; a folder can be a source only after it was chosen there. To show a skill in the file manager, the page names the skill, not a folder.
- Instructions are shown as formatted text, without images, HTML or links that work. "Exactly as written" shows the file itself. Hidden characters are made visible in both.

## Packages and updates

`.github/workflows/packages.yml` builds a `-setup.exe`, a `.dmg` and `.deb`s. It then installs and starts each on a clean computer. On Windows it also updates from one version to the next, after offering two updates that have to be refused: a changed file, and an old version that claims to be new.

- `packaging/licences.sh` collects the licences of all libraries, fonts and icons into the package, and stops at one that nobody has looked at. Settings shows the list.
- There is no AppImage: it would contain the system's own libraries, which are under the LGPL and bring duties of their own. A `.deb` uses those that are installed.
- The app looks for a new version at each start and once a day, downloads it, and installs it only when asked. It accepts only a file that is signed with our key for the version it is announced as (`requireSignedVersion`).
- A copy built from source has no updater. The settings for it are in `src-tauri/tauri.release.conf.json`, which only a release uses.

### The signing key

Whoever has the key can give every installed app a new version, so it belongs to the person who publishes. **If it is lost, installed apps cannot be updated any more.** Keep a copy of the file and its password in a safe place. It is made once:

```sh
npx tauri signer generate -w ~/.tauri/prowess.key
```

The content of `prowess.key.pub` goes into `tauri.release.conf.json` as `plugins.updater.pubkey`. The other half goes into the repository's secrets, as `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

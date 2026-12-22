# Prowess for the desktop

The same engine as the command line, in a window. An early version, not part of the releases yet.

![Three panes: groups and agents, the skills with who can use them, and the details of one](screenshot.png)

```sh
npm ci
npm run tauri dev                  # run it
npm run tauri build -- --no-bundle # build it
npm test                           # test the screens
cd src-tauri && cargo test         # test what is behind them
```

You need Node 22 or newer, Rust, and [what Tauri needs](https://tauri.app/start/prerequisites/) on your system. To try it without touching your own skills, set `PROWESS_HOME` to an empty folder and open a test project.

## What it does

- Lists every skill by name, with the agents that can use it. A click on an empty ring gives it to one more.
- Groups them: updates, danger signs, changed on disk, disabled, from other tools, and by agent.
- Shows a skill's instructions, files, safety check and origin, also before it is installed.
- Shows line by line what an update changes, and undoes the newest change.
- Shows what agents ask for through `prowess mcp`, to read, install or dismiss.
- Starts a skill of your own, and installs skills from a folder.
- Opens a project, writes its `prowess.toml`, and installs what that file asks for.

It works like other desktop programs: right click for everything a skill can do, Ctrl or Shift click to choose several, panes that can be resized, and back and forward.

| Keys | |
|---|---|
| Ctrl K | Go to a skill or page, or run a command |
| Ctrl F | Filter the list |
| ↑ ↓, Space, Ctrl A, Delete | Move, choose, choose all, remove (asks first) |
| Ctrl 1 to 8, Alt ← → | Pages, back and forward |
| Ctrl B, F5, Esc | Sidebar, read again, close the details |

## How it looks

- Quiet greys, and colour only where it says something. Amber means one thing: an agent can use it, or press here. Light is light everywhere.
- A skill's icon comes from the words in its name; `src/topics.ts` has the list. A name that says nothing gets its letters.
- Colours are named in `src/styles/base.css`, for light and dark together. Text keeps a contrast of at least 4.5.
- On Windows 11 the frame is Mica, which the system draws. Elsewhere it is a plain colour.
- The typeface is Mona Sans, with JetBrains Mono for files and versions (both OFL). Icons are the free Hugeicons (MIT). All of them are part of the app, so nothing is loaded from the internet.

## How it is built

- `src-tauri/src/desk.rs`, `look.rs`, `own.rs` and `project.rs` answer the window by calling the engine. No decision about skills is made anywhere else in this folder.
- `src-tauri/src/view.rs` holds the types both sides share. `src/bindings.ts` is generated from it; after a change, run `cargo test` once with `UPDATE_BINDINGS=1`.
- Every change goes through a plan. The window gets the plan's number, and only the newest plan can be applied, once.
- The web view can call our own commands, and move, size and close its own window. Nothing else: no files, no shell, no network. Folders are chosen in a system dialog that Rust opens, or from the projects opened before; a folder can be a source only after it was chosen there. To show a skill in the file manager, the page names the skill, not a folder.
- Instructions are shown as formatted text, without images, HTML or links that work. "Exactly as written" shows the file itself. Hidden characters are made visible in both.

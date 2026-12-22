# Prowess for the desktop

The same engine as the command line, in a window. An early version, not part of the releases yet.

![The Installed page: a grid that shows which agent can use which skill](screenshot.png)

```sh
npm ci
npm run tauri dev                  # run it
npm run tauri build -- --no-bundle # build it
npm test                           # test the screens
cd src-tauri && cargo test         # test what is behind them
```

You need Node 22 or newer, Rust, and [what Tauri needs](https://tauri.app/start/prerequisites/) on your system. To try it without touching your own skills, set `PROWESS_HOME` to an empty folder and open a test project.

## How it looks

- Amber means one thing: an agent can use it, or press here.
- Every skill has a dot pattern made from its name. Skills of one source share a colour.
- Colours are named in `src/styles/base.css`, for light and dark together. Text keeps a contrast of at least 4.5.
- The typeface is Mona Sans, with JetBrains Mono for files and versions (both OFL). Icons are the free Hugeicons (MIT). All of them are part of the app, so nothing is loaded from the internet.

## How it is built

- `src-tauri/src/desk.rs` answers the window by calling the engine. No decision about skills is made anywhere else in this folder.
- `src-tauri/src/view.rs` holds the types both sides share. `src/bindings.ts` is generated from it; after a change, run `cargo test` once with `UPDATE_BINDINGS=1`.
- Every change goes through a plan. The window gets the plan's number, and only the newest plan can be applied, once.
- The web view can call our own commands, and move, size and close its own window. Nothing else: no files, no shell, no network. A file of a skill is shown as text, with hidden characters made visible. Folders are chosen in a system dialog that Rust opens, so the page never names one.

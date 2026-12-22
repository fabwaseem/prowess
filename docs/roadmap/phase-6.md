# Phase 6: Desktop application

**Complexity:** XL · **Depends on:** Phases 1–4, stable engine API

**Done:** Installed, with who can see what; Discover; Health; History with undo; and the plan review in front of every change. It follows the system's light or dark setting. Clicked through on Windows with real skills. See [the app's README](../../apps/desktop/README.md).

**Left:** project files and policies, settings, details of one skill, comparing file contents, cancelling a download, taking over skills from other tools, macOS, a run with 5,000 skills, a screen reader pass, and packages: before shipping any, the licences of the libraries in the app have to be checked as they are for the command line.

This started before the engine has been stable for two releases, which was the plan. The window therefore gets its own types, so a change in the engine stops at `view.rs`.

## Objective

The same engine for people who prefer a window.

## Features

- Fourteen screens from the brief, grouped as Discover, Installed, Agents, Security, Project and Settings
- Plan review before every change, identical to the CLI plan
- Side-by-side view of what an update changes
- Keyboard-first, light and dark, WCAG 2.2 AA

## Technical tasks

- Tauri 2, React, TypeScript and Vite; types generated from Rust
- Versioned commands and progress events with cancellation
- Minimal Tauri permissions; no shell or file access from the web view
- Virtualised lists; one design system

## Acceptance criteria

- No package logic in TypeScript
- Usable with 5,000 skills
- Every action works from the keyboard

## Testing

- Vitest, Playwright and engine contract tests
- Screen reader pass on Windows and macOS

## Risks

- Engine API changes → start only when it has been stable for two releases
- Web view differences between systems → test all three

## Done when

Every CLI workflow can be completed in the app on three systems.

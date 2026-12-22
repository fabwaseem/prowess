# Phase 6: Desktop application

**Complexity:** XL · **Depends on:** Phases 1–4, stable engine API

**Done:** the skills in three panes, as a list that shows who can use what or as icons; groups and agents in the sidebar; giving a skill to one more agent; the details of a skill, its safety check and its files, also before installing it; a comparison of what an update changes; Discover; projects with their `prowess.toml`; Safety; Health, with the policy; History with undo; Agents, with who gets new skills; a menu on right click; commands on Ctrl K; light and dark; suggestions from agents; starting a skill; installing from a folder; and the plan review in front of every change.

Clicked through on Windows with real skills, except taking over a skill whose source is known, which only has tests with a stand-in, and the two that open a system dialog to choose a folder. With 5,000 skills the list is there 1.3 to 1.7 seconds after the start (8 seconds the first time a new build ran), and filtering takes about 0.1 seconds. See [the app's README](../../apps/desktop/README.md).

Packages for Windows, macOS and Linux are built, installed and started on clean computers by a workflow, and the app updates itself.

**Left:** editing policies, cancelling a download, use by hand on macOS and Linux, a screen reader pass, certificates from Microsoft and Apple so that their systems do not warn, and packages for Linux systems other than Debian and Ubuntu.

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

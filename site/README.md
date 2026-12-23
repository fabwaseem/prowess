# The website

A Next.js app. It needs Node.js 22 or newer.

```sh
npm install
npm run dev     # http://localhost:3000
npm test        # which file each system gets, and the rules of the demos
npm run build
```

## On Vercel

Import the repository and set **Root Directory** to `site`. Nothing else is needed, no keys either.

## What keeps itself up to date

- **Downloads:** `/download/windows`, `/download/macos`, `/download/linux` and `/download/linux-arm` always lead to the newest release. They read `latest.json`, the file the app's own updater uses, at most once a minute. If it cannot be read, they lead to the releases page.
- **Version, file sizes and "New in version":** from the same release and `CHANGELOG.md` on `main`.

## What does not

- `lib/agents.ts` follows `COMPATIBILITY.md`. The folders in it follow `crates/prowess-agents/src/placement.rs`.
- `lib/catalogue.ts` is what the app showed on one day, for the demo at the top.
- `public/img/` has the pictures of the app, 1860 × 1200, in light mode.

The fonts and logos have their licences beside them. The logos belong to their owners.

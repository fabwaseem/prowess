# Phase 5: Registry and discovery

**Complexity:** XL · **Depends on:** Phases 3 and 4

**Done:** the client for the discovery draft (`web:example.com`), checked with Cloudflare and Vercel. A site keeps only its newest version, so `install --frozen` fails once the site has changed; `update` accepts the new one.

Websites can also be added to `search`.

Skills, MCP servers and plugins can be discovered in the app and with `discover`. Two workflows make the lists of skills and servers each day.

`pack` turns a folder of skills into such a website: static files for any host. A test installs from one that it made. `create` starts a skill.

**Left:** everything that needs a server someone runs and moderates.

## Objective

Find skills beyond your own sources without a single point of control.

## Features

- Client for the well-known discovery draft, digest checked before unpacking
- Several registries with explicit priority and scoping
- Reference server: search, versions, publishers, advisories
- Publish with an identity from the CI provider instead of long-lived tokens
- Web interface and documentation site

## Technical tasks

- Axum or Next.js API over PostgreSQL: decide after a spike
- Tokens in the operating system's credential store
- Submit missing parts as proposals to the draft

## Acceptance criteria

- Everything in Phases 1–4 works with no registry configured
- A static file host works as a registry
- A name can never move silently from one registry to another

## Testing

- Malformed, slow and hostile server fixtures
- Archive fuzzing
- Playwright for the web interface

## Risks

- The draft changes → version the client
- Moderation and hosting cost → launch only with a named owner

## Done when

Two independent registries, one of them static files, work with the released client.

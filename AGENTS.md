# RustCity

RustCity is an open-world 3D life simulation. The first 3D milestone uses Rust
and Bevy. Read `docs/GAME.md`
for the product and [public lead record #2](https://github.com/HaakTuah/rustcity/issues/2)
for authority and scope. Keep the synthetic terminal town, live week and recorded replay
as frozen controls.

The owner decides. Use the role named by the owner or your brief. If neither names a role, first follow
`core/roles/builder.md` on when to ask the owner. Unless using Claude Code, read
`core/tools/other-builders.md` at the start of every task.

## The core

This project takes the shared rules in `core/` by `core-manifest.md`, whose slots and names fill the core's words. A
builder reads these whole at the start of every task (Claude Code, Kiro and Antigravity pull them in through their
entry files; any other tool: open each file named):

<!-- The core's part: a sync writes it; write yours outside. -->
@core-manifest.md
@core/floor/security.md
@core/roles/builder.md
@core/roles/shared/how-to-work.md
@core/roles/shared/inbox.md
@core/roles/shared/work-flow.md
<!-- The core's part ends. -->

Imports never assign work. Keep shared duties and read what your role and task require
with `node core/scripts/reading.mjs <role> --issue <its issue> --tool <tool>`.

## Where things are

| What | Where |
| --- | --- |
| The queue, in order: what is next and in flight | `docs/PROGRESS.md` |
| Security: what this project adds to the floor; who might attack it | `SECURITY.md`, `docs/threat-model.md` |

## Starting a task

Start from your brief if given one. Only builders without a brief take these steps.

1. Read `docs/GAME.md`, then take the next free issue in `docs/PROGRESS.md`. Its issue text is the spec.
2. Read what that command prints for it, as a builder, and what that entry names.

## Commands

Use Rust 1.85+ with `wasm32-unknown-unknown`, Clippy, rustfmt, Python 3.11+ and the Node version in `core/.node-version`.
Isolate **all** project code, including Cargo checks. Block network access and use a
disposable environment without credentials, shared writable caches, trusted checks
or publishing access. See `core/setup/reference-rust.md` and the Linux bubblewrap
invocation in `.github/workflows/game.yml`.

- `bash scripts/test-game.sh` checks the two control crates, JavaScript, Python,
  individual receipts, browser-engine save parity and the simulation boundary.
  It reads all three manifests and locks. Its Rust 1.85.1 job leaves the client
  graphs and tests for the next command.
  The selector requests the whole suite. The project runs it. Add `--browser` for
  Playwright and Chromium or `--survey` for the six weekly comparisons.
- Also run `bash scripts/test-window.sh` with Rust 1.97.1 or newer, the same
  targets and components and an isolated, reviewed Cargo cache.
  The script verifies all three dependency graphs for both targets, requires
  a deliberate forbidden edge to fail, runs native client tests and checks
  WebAssembly. Use `--local-scenes` only in a separate private build with
  approved inputs outside Git. See `window/README.md` for graphical checks.
  This second job is local. A passing controls job alone cannot qualify the client.
- `README.md` covers the direct simulation and offline replay. Check pay by resident,
  job and day. Keep inputs synthetic and saves and generated pages out of Git.
- `node core/scripts/install.mjs all types` installs the core checks.
  Run `node core/scripts/attached.mjs` to see remaining gaps.

## Review guidelines

Every reviewer, the code reviewers and the security reviewer included, reads `core/roles/shared/review-guidelines.md` whole
and judges the change by it, with `SECURITY.md` and the floor.

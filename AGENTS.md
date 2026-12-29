# RustCity

RustCity is a household simulation. A player can direct one household and visit the others.
Rust advances the town headlessly. The terminal and A week at home play live.
The original Six minutes together page replays recorded histories. Preserve both synthetic
towns as regression fixtures. Keep the browser prototype stable.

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

1. Take the main lane's next entry in `docs/PROGRESS.md`. Its issue is the spec; a stage with no issue, its text there.
2. Read what that command prints for it, as a builder, and what that entry names.

## Commands

Use Rust 1.85+ with `wasm32-unknown-unknown`, Clippy, rustfmt, Python 3 and the Node version in `core/.node-version`.
Isolate **all** project code, including Cargo checks. Block network access and use a
disposable environment without credentials, shared writable caches, trusted checks
or publishing access. See `core/setup/reference-rust.md` and the Linux bubblewrap
invocation in `.github/workflows/game.yml`.

- `bash scripts/test-game.sh` checks both crates, JavaScript, Python and full browser-engine save parity.
  The selector requests the whole suite. The project runs it. Add `--browser` for
  Playwright and Chromium or `--survey` for the six weekly comparisons.
- `README.md` covers the direct simulation and offline replay. Check pay by resident,
  job and day. Keep inputs synthetic and saves and generated pages out of Git.
- `node core/scripts/install.mjs all types` installs the core checks.
  Run `node core/scripts/attached.mjs` to see remaining gaps.

## Review guidelines

Every reviewer, the code reviewers and the security reviewer included, reads `core/roles/shared/review-guidelines.md` whole
and judges the change by it, with `SECURITY.md` and the floor.

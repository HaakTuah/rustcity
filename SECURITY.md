# Security

The floor's rules hold here whole: `core/floor/security.md` and `core/floor/topics/`. This file adds, under the
floor's numbers, what only this project has and what the floor leaves to it; who might attack it is
`docs/threat-model.md`, with the floor's.

## What this project adds

3. **The protected files,** besides those the floor names:
   - **the trusted builder:**
     As the floor has it.
   - **the rule files:** `docs/threat-model.md`;
   - **the checks on the work:** the configs of the core's copies, shape, reading-size and licence checks
     (`checks/copies.json`, `checks/copies-baseline.json`, `checks/shape.json`, `checks/shape-baseline.json`,
     `checks/sizes.json` and `checks/licences.json`), the licence audit (`checks/licences-audit.json`),
     the type baselines under `checks/`, `checks/names.json`, `checks/reading.json` and `scripts/test-game.sh`.
5. **Untrusted input, and its checks:**
   - Saved towns. `src/slots.rs` restricts slots to one decimal digit and checks file type and size.
     `src/save.rs` checks the format, checksum and reconstructed world. A checksum detects corruption
     but cannot establish who made a save. The limits: 10 slots, up to 2,357,156 bytes per file,
     version 4 at most. The hostile tests: `src/save.rs` and `tests/commands.rs`.
   - Saved sessions. `examples/replay_session.rs` bounds standard input and the two regular files.
     `src/play/replay.rs` checks each order by replay with the original plan and streets and compares
     the canonical result. The limits: version 1, 2,097,152 bytes, 32,768 orders, 2,688 ticks and
     250 pending plans, one per home. The header alone only previews the time.
     Checksums detect corruption and cannot authenticate a file. Keep snapshots and orders local.
     The hostile tests: `tests/portable_session.rs` and `examples/replay_session.rs`.
   - Saved weeks. `play/replay.py` and `play/web/book.js` read imports. The limits: 100,000 bytes.
     Version 1 holds the town (0 or 1), a 32-bit unsigned seed, a home (0 to 249) and up to 1,600
     turns of one to three orders. Browser storage also goes through `play/web/rules.js` but
     lacks the file size check. The hostile tests: `play/tests/test_replay.py` and `scripts/test-game.sh`
     exercise the native reader. Browser rejection paths still need their own tests.
   - Mapped plans. `src/main.rs` bounds reads and `src/mapped.rs` checks roles, capacities, coordinates
     and identifiers. The limits: version 1, 65,536 bytes, 250 homes, 50 jobsites and 190 bytes per
     data row. The hostile tests: `tests/mapped.rs`.
   - Street graphs. `src/roads.rs` checks topology and `src/routing.rs` checks bindings and lengths.
     The limits: version 1, 2,097,152 bytes, 20,000 nodes, 40,000 edges, 2,000 anchors, 64 bytes per
     row and 500,000 points in stored routes. The hostile tests: `src/roads.rs` and `tests/street_play.rs`.
   - Building examples. `src/buildings.rs` validates typed fields and unique IDs.
     The limits: version 1, 65,536 bytes, 256 records, 128 bytes per record and 32 bytes per ID.
     The hostile tests: `src/buildings.rs`.
   - Piped commands. `src/terminal.rs` checks complete commands, ranges and remaining ticks.
     The limits: 96 bytes per line and 2,688 quarter-hours per game. The hostile tests: `src/terminal.rs`.
7. **What ships, and its policy:**
   The prototype runs from source on the player's machine. Cargo builds two local packages
   with no external crates. The live page bundles WebAssembly, its scripts, two fonts and their notices. The exporter writes a new offline page from synthetic histories and the
   files in `view/`. Generate it yourself. An HTML file from someone else can contain arbitrary scripts.
   Keep imported plans, street files, route exports and saves local. A save can include a whole graph.
   The project test job selects Rust 1.85.1. The manifest's Rust 1.85 is a minimum.
10. **Licences:** the core's licence check with this project's config (`checks/licences.json`), and its audit of
    what no lockfile holds (`checks/licences-audit.json`).
    Keep the font notices with the live page and the core's own notices with that copy. No licence for the game is
    granted by adopting the tooling.

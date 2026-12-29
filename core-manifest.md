# Core manifest

Core: HaakTuah/agent-core at 4b194a57d90f1fddee189ffea4d3897aaf36b5f7, copied whole under core/ (never edited here).
Paths: in the core's files, one into floor/, roles/, tasks/, tools/, kinds/, scripts/, setup/ or archive/ is under core/; any other is ours.
Floor: whole. Kinds: screens, game.

## Names
- A task: an entry of the queue in `docs/PROGRESS.md`.
- The main lane: that queue, in order.

## Slots
| Slot | Here |
| --- | --- |
| *owner's account* | `HaakTuah` |
| *progress file* | `docs/PROGRESS.md` |
| *purpose page* | `docs/GAME.md` |
| *game page* | `docs/GAME.md` |
| *report* | the PR's description |
| *settling references* | `AGENTS.md` and the entry's own text |
| *descriptions* | the project's README and `AGENTS.md` |
| *copies check* | `core/scripts/copies.mjs` with `checks/copies.json` |
| *size marks* | `checks/sizes.json` |
| *large file* | over 50 KB |
| *one at a time* | the main lane's entries |
| *design-checked PRs* | none yet |
| *review reference* | the entry's own text |
| *planning design* | none yet |
| *hard work* | an entry's hardest problems |
| *major version checks* | the project's own tests |
| *other builders' checks* | the project's own tests |
| *quick check* | `node --check play/web/boot.js` |
| *computer players* | Residents follow the rules in `src/routine/`, `src/schedule.rs` and `src/step.rs`. The prototype has no competing AI controller. |
| *measured players* | `examples/household/survey.rs` tries every household as sole buyer, then all buyers, against the same town with no buyers. |
| *what they are shown* | `src/routine/record.rs` supplies household members, budgets and clocks. Selection belongs to Game and stays outside the world step. |
| *use-against-ignore measurement* | `cargo run --release --locked --offline --example household -- --survey` prints six paired weekly comparisons of pay, cash, meals and travel. |
| *where the numbers go* | `evidence/household-survey.txt` |
| *where rules are taught* | `README.md`, `docs/GAME.md`, `play/web/book.js`, `play/web/rules.js`, `src/terminal.rs`, `window/README.md`, `window/src/hud/` and the walkthrough in `view/home.html` and `view/home.js` |
| *mutation tool* | `none`: its code holds files ending .rs, of a language the core's list gives no mutation tool for (`core/scripts/mutation-tools.json`) |

## Tools
The core's default (`core/tasks/roles.md`, "Tools are preferences"), save each role a row orders otherwise.

| Role | Preferred | When it is not at hand |
| --- | --- | --- |

## Pace
None set: no session slows work to save usage (`core/roles/orchestrator.md`, "The pace is the owner's").

## Differences
- `.github/workflows/codeql.yml` names the game's languages and calls the pinned
  reusable workflow. Review its language support and update the pin at each sync.

# Task NM: the Colonists' new display names (design changes 0534 and 0542)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 40 tool calls, a hard limit.**

## The design
- `artifacts/designer/changes/0534-observer-rename.md`: the Colonists' Scout is named **Observer** (the Robo Portal's W). Not in the game yet: it is a greyed planned button.
- `artifacts/designer/changes/0542-form-naming.md`: the weapon forms are named **Unit (Form)**: **Legionnaire (Sabre)**, **Legionnaire (Rifle)**, **Slinger (Missile)**, **Slinger (Rifle)**. The Slinger isn't in the game yet: the Bio Portal's W is a greyed planned button, and a new Slinger is a Slinger (Missile).
- Display names only: no rule or number changes. Their Verification items are your acceptance.

## As built
- **The Legionnaire's names:** the `name` of each form's def, `crates/sim/src/defs/colonists/units/sabre_legionnaire.rs` and `rifle_legionnaire.rs`; the Convert hints in `crates/game/src/hud/info_panel/hint.rs` (grep `Convert to`); the Convert button's name comes from the kind's name (`command_ui/interface/commands/table.rs`, `named("Convert to", kind)`).
- **The planned buttons:** `crates/game/src/command_ui/interface/templates/planned.rs`: `Planned::Scout` (name "Scout", tag `ST`) and `Planned::Slinger` (name "Slinger", tag `SLR`). Grep `Scout` in `crates/game` for every use: the Robo Portal's template, its hint (`W: Train Scout`), the tests that expect the name or the tag, and comments that explain other kinds' tags by "ST is the Scout's".
- **Snapshots and generated docs:** the panel snapshot `crates/game/src/command_ui/interface/tests/panels.snapshot.txt` (re-bless with `SC_BLESS=1`), and the controls doc (`UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls`).

## Goal
1. **The Legionnaire:** its forms are named "Legionnaire (Sabre)" and "Legionnaire (Rifle)" wherever the player reads them: the InfoPanel, the Bio Portal's button, the Convert hints ("R: Convert to Legionnaire (Rifle)").
2. **The planned buttons:** rename `Planned::Scout` to `Planned::Observer`, named "Observer", with the tag its rule gives (the doc on `Planned`'s tags: first and last letters, `OR`, if no other label has it; the kinds' label test checks uniqueness). `Planned::Slinger` is named "Slinger (Missile)"; its tag stays `SLR`. Comments that explain a tag by "ST is the Scout's" lose that clause, since `ST` is free now (no history in comments).
3. **The player's guides:** in `docs/playtest/README.md`, `m3.md` and `m5.md`, the player-facing names: "Sabre Legionnaire" becomes "Legionnaire (Sabre)" (plural "Legionnaires (Sabre)"), the same for Rifle, and the Robo Portal's Scout becomes the Observer. Leave `docs/architecture/` and the computer players' comments as they are.
4. **Keep the kinds' identifiers:** `ObjectKind::SabreLegionnaire` and `RifleLegionnaire` stay, since saves and replays name them. Don't rename modules or files.
5. **One look:** a 720p screenshot of the InfoPanel with a Legionnaire (Rifle) selected, to check the longer name fits. Find how the client's QA shots are taken with `grep -rn 'screenshot' docs/architecture/client-architecture-placement-and-tests.md`, read the PNG yourself, and give its path in your report.

## Checks
- **While you work:** `cargo test --workspace --test game` and the client's lib tests (`cargo test -p space_crystals --lib`).
- **At the end, once each:**
  - `cargo test --workspace --no-fail-fast` to the end (a def name can be in a sim test);
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `NM: the Colonists' display names (0534, 0542)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **Goldens:** don't re-bless any. If one moves, stop and report it.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines: what was renamed, and where; the Observer's tag; the screenshot's path and whether the name fits; the checks; anything left.

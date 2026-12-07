# Task M9: a building upgraded in place to its next stage (design change 0549)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "M6 in the ruleset's form (T101): your checklist". Their rules on reading, tests, comments, budget and handoff apply. **Your phase is a mechanic**, in the sim. **Your budget is 70 tool calls, a hard limit.**

## The design
- `factions/colonists/structures/README.md > Portal Upgrade Line`, its `> Upgrading a portal` (the rules), and `> Portal Exits (energy doorway)`;
- `factions/colonists/structures/bio_portal.md` (its panel's V and the UpgradeProgress), `heavy_portal.md` and `star_portal.md` (their numbers and panels: for the tests' sake only; their kinds come later);
- **the change entry** `artifacts/designer/changes/0549-portal-upgrade.md`, with its Verification. In short:
  - **V** upgrades a portal to its next stage, only with an **empty build queue** (refused otherwise). It is **paid when ordered**.
  - **During it**, the portal **stays its lower stage** (kind, stats, HP and Shields, exits, panel); it produces nothing and nothing can be queued; a progress shows; its rally point can be set and is kept.
  - **X** cancels it with a **full refund**; it stays the lower stage and can produce again.
  - **At completion** it becomes the next stage in place (the same footprint and orientation); its MaxHP and MaxShields change, and its current HP and Shields change by the same amounts, so its damage stays.
  - Destroyed during it: the payment is lost.
  - Several portals selected: V goes to each one that can upgrade, as many as the resources pay for, as group production does.

## As built
- **The closest model:** the Syndicate Tunnel's tier upgrade, `crates/sim/src/sim/upgrades.rs` (its module doc: the price, the gate, the start, the frames, completion, cancel; `tunnel::Operation::Upgrading`). It stays its lower tier until completion, as a portal will. Reuse its shape, not its tunnel specifics.
- **A kind change in place:** `crates/sim/src/sim/transform.rs` and wherever an object's kind is changed (grep `change_kind`); the capability registry handles per-capability state on a kind change (`docs/architecture/object-model-state.md`, grep "capability").
- **Production:** the build queue and group production (`crates/sim/src/production*`, `sim/producers*`; `docs/architecture/production.md`, grep "group" and "queue"). The command gate and its refusals: `crates/sim/src/sim/gate*` and `Reject`.
- **New object state, saved and hashed only while set:** grep `docs/architecture/object-model-state.md` and `replays-and-golden-hashes.md`, and follow how the capability registry adds one.
- **New `Command` and `Reject` variants** go last, so recorded replays still load (`docs/architecture/commands-events-replays.md`).

## Goal
1. **The def:** an optional upgrade on a structure's def (`StructureDef`, at its end, `NONE` default): the kind it becomes, its cost and its frames. No kind of the game has one yet: the Bio Portal's and the Heavy Portal's come with the Heavy Portal's phase.
2. **The commands:** Upgrade (V) and Cancel Upgrade (X), through the gate, which refuses V for a building with no upgrade, one already upgrading, one with a non-empty queue, one not finished, or one its owner can't pay for, each with its own refusal reason; and refuses Train and the other production commands while it upgrades. Several selected: each that can, while the resources last, as group production does.
3. **The state:** the upgrade in progress (its target and frames done) on the object, saved and hashed only while set. Its frames run one a tick, as the Tunnel's do.
4. **Completion:** the kind change in place, keeping position, footprint, orientation, owner, rally point and selection; the maxima move and the current HP and Shields move by the same amounts. Cancel: full refund, nothing else changes. Destruction mid-upgrade: nothing refunded.
5. **Events** the client will need (an upgrade started, cancelled, completed), if the existing events don't already tell it; and an accessor for the progress (for the client's progress bar).

## Tests (with `TestDef`: give a Colonists portal's def an upgrade to another existing structure kind as a stand-in)
- 0549's Verification, in the sim's terms: V refused with a unit queued; with an empty queue, paid, producing nothing, still its old kind for the whole time; X refunds in full and production works again; a damaged portal (−50 HP) upgraded keeps its damage against the new maxima; the rally point kept; an upgrade of a second stage from the first's result.
- Refusals: already upgrading; not finished; can't pay; no upgrade in its def.
- Group: several selected, resources for two of three: two upgrade.
- Destroyed mid-upgrade: nothing refunded, no event of completion.
- Save and load mid-upgrade: the same state and hash.

## Behaviour, goldens, perf
- **Goldens:** none may move (no kind has an upgrade). A golden that moves is a bug: stop and report it.
- **Perf:** a tick with no upgrade under way costs what it does now.

## Docs
`docs/architecture/production.md` (a paragraph on upgrades in place), and your module's doc.

## Checks
- **While you work:** your module's lib tests and the program that holds the production tests (find it in `crates/sim/Cargo.toml`).
- **At the end, once each** (by about 55 of your calls):
  - `cargo test --workspace --no-fail-fast` to the end;
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings` (a new `Command` variant may need arms in the client and `crates/ai`: build the whole workspace);
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the seed sweep and the perf A/Bs.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Running beside you
**The Colonists' entities** are added one phase at a time beside you (the six tech buildings, then the Slinger): defs under `crates/sim/src/defs/colonists/` (the Bio Portal's `bio_portal.rs` among them), `kind_registry!` in `defs.rs`, `weapon_conversion.rs`, the client kinds (`crates/game/src/kinds*`), the panels (`command_ui/interface/templates/`, `planned.rs`) and the hints. Don't edit those files; don't add kinds.

## Commits
- **One commit:** `M9: a building upgraded in place to its next stage (0549)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once V and completion are green, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The design:** don't change its rules or numbers. Don't build the Heavy or Star Portal kinds, their panels or the client's V button (the next phases).
- **The Tunnel's upgrade:** leave its behaviour as it is.
- **Goldens:** don't re-bless any.
- **Paths:** don't write into the main checkout or edit anything under `artifacts/`.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 7 lines: the def; the commands and refusals; the state; completion, cancel and destruction; the events and the progress accessor; the tests; the checks and anything left.

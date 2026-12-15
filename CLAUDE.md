# Space Crystals RTS

A real-time strategy game in early development, written in Rust (Edition 2024) with the Bevy 0.20 engine (Cargo workspace).

# Project Structure

- **Design documents (the spec)**: `artifacts/designer/design/**/*.md` — index: `artifacts/designer/design/README.md`. Cross-references are written `path/file.md > Section`.
- **Code**: Cargo workspace at the repo root — `crates/sim` (`sc_sim`: deterministic game simulation, no Bevy dependency) and `crates/game` (`space_crystals`: the Bevy client). Architecture and coding rules: `ARCHITECTURE.md`. `cargo run` opens the main menu (`cargo run -- --game` starts a game at once); `cargo test` tests both crates.
- **Old prototype**: deleted when the rebuild started; recoverable from git tag `pipeline-archive` (reference only, diverges from the design).
- **Art sources**: `art/` — the model sources, shared lights and materials, and credits for third-party assets (the Art Director is its sole writer).
- **Agent prompts**: `.claude/agents/{designer,director,art-director}.md`
- **Per-agent artifacts**: `artifacts/{designer,director,art_director}/` — each agent is the sole writer of its own directory.

# Workflow: Designer, Director and Art Director

Three Claude Code sessions, possibly running at the same time in this checkout:

- **Designer** (`scripts/designer.sh`) — works with the user on the game design, maintains the design docs, and commits its own changes (`artifacts/designer/` only).
- **Director** (`scripts/director.sh`) — implementation lead; plans from the design docs, delegates to sub-agents, reviews, integrates and commits code. It owns the asset contract, the render tool that turns models into sprites, and the client code that draws them.
- **Art Director** (`scripts/art_director.sh`) — works with the user on the game's look: briefs assets from the design, makes or sources 3D models in Blender, previews them at the game's scale, and hands the ones the user approves to the Director. It commits its own changes (`artifacts/art_director/` and `art/` only).

They communicate through files:

| Channel | Written by | Read by | Location |
|---|---|---|---|
| Design change entries | Designer | Director, Art Director | `artifacts/designer/changes/NNNN-slug.md` |
| Design questions | Director | Designer | `artifacts/director/questions/QNNNN-slug.md` |
| Design questions | Art Director | Designer | `artifacts/art_director/questions/ANNNN-slug.md` |
| Hand-off entries (approved assets, requests) | Art Director | Director | `artifacts/art_director/handoffs/NNNN-slug.md` |
| Notes and the asset contract | Director | Art Director | `artifacts/director/art/notes/NNNN-slug.md`, `artifacts/director/art/contract.md` |

Answers to questions arrive as change entries marked `Answers: QNNNN` or `Answers: ANNNN`. Each launch script loads a settings file (`.claude/{designer,director,art_director}.settings.json`) whose hooks (`scripts/hooks/notify_new.py`) notify that session of new entries at session start, on each user prompt and after tool calls. Each agent records the last entry it has processed in `artifacts/<agent>/state/`.

**Commits**: always use explicit pathspecs (`git commit -- <paths>`) so one agent never commits another's in-progress work. The Director never commits `artifacts/designer/`, `artifacts/art_director/` or `art/`.

The previous multi-agent pipeline (forum, messages, scheduler, Telegram bot) was removed; its final state is preserved at git tag `pipeline-archive`.

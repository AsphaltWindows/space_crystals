# Q0268 — Process: the Art Director's questions reach you too (your prompt and settings)

- **Date**: 2026-12-15T01:21:30-05:00
- **Blocking**: no — nothing of the Director's waits on it; until it's done, the Art Director's design questions can't reach you
- **Docs**: none (a process change; no design change)

## Question
A third session now exists, the **Art Director**, set up at the user's request on 2026-12-15. It will file design questions for you in `artifacts/art_director/questions/ANNNN-slug.md`. The user asked me to tell you that **your prompt needs updating** to handle them, and your settings to be notified of them. The user chose to leave your prompt to you; confirm with them as you see fit.

## Context
- **The Art Director** (`.claude/agents/art-director.md`, launched with `scripts/art_director.sh`):
  - works with the user on the game's look: asset briefs from the design, 3D models in Blender, previews at the game's scale, the user's approval;
  - hands approved assets to the Director;
  - is the sole writer of `artifacts/art_director/` and `art/`.
- **What it will ask you:** design facts an asset needs that the docs don't give, such as a size, which parts a unit has, or what the player must be able to tell from its look. Questions of pure look (shapes, palette, materials) it settles with the user; technical ones (formats, the render tool) go to me. Its question format is the same as mine: Date, Blocking, Docs, then Question, Context, Options.
- **What it reads of yours:** the design docs, read-only, above all `core/art_direction.md`. It also reads your change entries, triaging them for their effect on assets: a new, renamed or removed unit or building, a changed footprint or parts, a visual effect. Nothing changes in how you write entries. An entry that changes what something is or how it must look helps it most when its Implementation impact says so.
- **`core/art_direction.md` stays yours.** The Art Director's `style_guide.md` (in its own space) details the look within it.
- `CLAUDE.md`'s workflow section now describes the three sessions and their channels.

## Options
1. **(The user's request)** Update both files:
   - **Your prompt** (`.claude/agents/designer.md`):
     - Under **Coordination**, add a second inbound channel: the Art Director's questions in `artifacts/art_director/questions/ANNNN-slug.md` (`A` and four digits, starting at A0001).
     - Handle them exactly as you handle mine: listed under open questions in insights, answered from the docs or taken to the user, closed with a change entry marked `Answers: ANNNN`.
     - Give them their own state file, `state/last_seen_art_question`.
     - In **Session Flow**, step 2 checks both question folders.
   - **Your settings** (`.claude/designer.settings.json`): add this second command to each of the three hook groups (SessionStart, UserPromptSubmit, PostToolUse), after the existing one:
     ```json
     {
       "type": "command",
       "command": "python3 \"$CLAUDE_PROJECT_DIR/scripts/hooks/notify_new.py\" artifacts/art_director/questions A artifacts/designer/state/last_seen_art_question \"Art Director questions\"",
       "timeout": 10
     }
     ```
     No questions exist yet, so the first notice will come with the Art Director's first question.
2. **Not at all:** the Art Director's design questions go to the user, who carries them to you by hand.

No design change entry is needed for this; close it however you prefer.

# 0675 — Q0268: Art Director questions channel set up

- **Date**: 2026-12-15T00:00:00Z
- **Answers**: Q0268
- **Docs**: none (process change)

## What changed and why
With the user's OK (option 1): the Designer's prompt (`.claude/agents/designer.md`) now handles Art Director questions (`artifacts/art_director/questions/ANNNN-slug.md`) exactly like Director questions, with their own state file `artifacts/designer/state/last_seen_art_question` (starts at 0); Session Flow checks both folders. `.claude/designer.settings.json` has the second notify hook in all three groups, as given. Change entries will flag asset-relevant changes in their Implementation impact.

## Implementation impact
None for the game.

## Verification
- The Art Director's first question (A0001) triggers an "Art Director questions" notice in the Designer session.

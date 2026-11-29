# Q0224 — Discovering an obstacle that can't be seen: by bumping into it?

- **Date**: 2026-11-29T09:24:34-05:00
- **Blocking**: no. Proceeding as built: a unit discovers an obstacle by seeing it; one it can't see blocks it until its re-plans run out, and its Move ends.
- **Docs**: `systems/controls/behaviors.md > PathKnowledge`, `factions/syndicate/units/shadebringer.md > Cover (toggle)`

## Question
A unit walks into an obstacle it can't see, for example an enemy structure inside smoke that it has never seen. Does it discover the obstacle by bumping into it, and re-route? Or does it only learn of what it sees?

## Context
PathKnowledge plans paths from what the owner knows, and says a unit that walks toward an obstacle it didn't know about discovers it and re-routes. As built, discovery is by sight. A structure comes into the player's knowledge when one of its tiles is Visible. Since DF, so does another player's deploying site.

Smoke hides what is inside it. A unit blocked by a structure in smoke re-plans on its player's knowledge, which still lacks the structure. Each new path runs into it again, and after its re-plans (about 104 ticks) its Move ends as failed. Found while fixing the enemy's paths round a deploying site (0505's Verification).

## Options
1. **As built, by sight only:** the blocked unit gives up its Move; the player must order it round. No hidden information leaks, but it looks like a stuck unit.
2. **Bumping discovers it:** a unit blocked by an unseen obstacle learns that the tiles it was blocked on are blocked, for its player's paths only, without seeing the object (no record of its kind or owner). It then re-routes. A small sim change: a new kind of path knowledge, hashed, that fades or stays like a record.
3. **Bumping discovers it, as a record:** as 2, but the player learns the structure itself, as if it had been seen at that moment.

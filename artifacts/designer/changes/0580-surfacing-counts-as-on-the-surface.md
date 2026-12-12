# 0580 — A surfacing DrillUnit counts as on the surface

- **Date**: 2026-12-12T16:15:00Z
- **Answers**: Q0251
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing work like vehicle deploy`; `systems/units.md > Underground Collision > Reserved while surfacing`; `systems/combat.md` (ValidTarget domain check; Damage domain note); `systems/mechanics/disable.md > Rules > Which targets`; `systems/mechanics/stealth_and_detection.md > Hidden`

## What changed and why
A DrillUnit that has **started surfacing** counts as **on the surface for visibility and targeting**: it is visible to every player who sees the spot and targetable by Ground attacks and Disable, from the start of surfacing (user, option 2). Its **mode** still changes only at completion (Deploy archetype), so it can't unload until then.

Rationale (from the discussion): the surfacing unit already physically occupies its reserved spot, so enemy units path around it. Under the old reading it was an invisible, unhittable obstacle. Now what blocks the spot is something you can see and hit, and surfacing becomes a vulnerable moment. Burrowing mirrors it: the unit stays on the surface, visible and targetable, until burrowing completes (unchanged).

## Implementation impact
- **Replaces** the Director's assumption (only once surfaced).
- Targeting / visibility checks treat "surfacing" as surfaced; hidden status ends at the start of surfacing.
- Disable can now land on a surfacing DrillUnit. The pause is already built (0571): it stays half-surfaced, then finishes surfacing on release.
- The surface-mode abilities (Unload etc.) still wait for completion.

## Verification
- Burrow a Subterranean Transport, then order Surface in enemy vision: the enemy sees it at once, and its units can attack it during the 48 frames.
- An enemy Psion Disables it mid-surfacing: the progress bar stops, and it resumes on release.
- Unload is unavailable until surfacing completes.

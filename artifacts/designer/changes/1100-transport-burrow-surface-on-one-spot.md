# 1100 — Burrowing or surfacing, the Transport is on one spot; the creep is art only

- **Date**: 2026-12-25T15:10:00Z
- **Answers**: Q0348
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Burrowing and surfacing drive it forward one length` (new "Where it is meanwhile" bullet); the stale "underground speed still old" note in its Placeholder stats is removed (the line below gives 160 su/s, as TR1 built)

## What changed and why
The user chose **option D**, the designer's proposal. While it burrows or surfaces, the Transport is on **one spot for everything**: shots, area damage, sight, collision, the reservation and its drawing.
- While **burrowing**, it is on its **start spot**.
- While **surfacing**, it is on its **end spot**, one length ahead.
- Its full Silhouette is on that spot the whole time.

The one-length forward creep (1064) is **art only**. The drawing shows the nose sinking forward into the ground within the start spot, or rising forward onto the end spot.

**Why not A** (moving position for everything, as built):
- The full sprite would slide into a building it burrows beside (1065 lets it burrow nose-first against one), or through units between the spots while surfacing.
- It could be hit where it is buried.
- Where it gets hit would differ from where it collides.

D matches the collision and reservation already built, keeps one full shape, and what players see is where it can be hit.

## Implementation impact
- **Replaces TR1's moving position** for targeting, area damage, sight and drawing. During Burrow it stays at its start position; at completion it is underground at the end position, one length ahead. During Surface it is at its end position from the first frame.
- **Unchanged**: collision and reservation (already on these spots), the 2 s timing, the clearance rules (1065), and visibility and targetability throughout (Q0251).
- **For the Art Director**: the burrow animation sinks the vehicle nose-first and forward within its own footprint over 2 s, and the surface animation raises it nose-first and forward within its end footprint.

## Verification
- **Burrowing**: burrow a Transport nose-first against a building. Its drawing stays on its own spot while sinking, and a blast on the building's far side doesn't hit it. It vanishes after 2 s and is later found underground one length ahead.
- **Surfacing**: surface a Transport with units standing between its position and the end spot. It appears on the end spot, never drawn through those units, and can be hit there from the start of surfacing.

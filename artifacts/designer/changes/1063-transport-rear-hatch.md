# 1063 — Subterranean Transport: infantry board and leave at the rear

- **Date**: 2026-12-25T08:10:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/subterranean_transport.md > Rear hatch` (new); `> Look` (pointer)
  - `systems/mechanics/carrying.md > Used by` (note)

## What changed and why
The look's "infantry enter and exit from the back" is **gameplay too**. The user chose option C: both boarding and unloading happen at the rear, as an exception to the Ground carrier's "around it".
- **Boarding**: on an Enter, infantry walk round to the Transport's rear and each boards on reaching its back edge. If it moves, they follow it to its rear.
- **Unloading**: Unload All places the passengers on the **nearest free spots behind it**.
- **Crowded**: passengers with no free spot behind stay aboard, as for every carrier. So in a tight spot, its facing decides whether it can unload.

Two details are designer readings, using the carrying doc's existing wording:
- reaching the rear edge counts as reaching it;
- "behind it" means the nearest free spots around its rear.

## Implementation impact
- **Enter on the Transport**: the target point is its rear, not its nearest edge. Infantry approaching from the front walk round it.
- **Unload All**: spots are searched from its rear outwards, behind it only. With no room behind, passengers stay aboard even if there is room in front or at the sides.
- Unchanged: it still only loads and unloads above ground, stops first when on the move, and has capacity 4.
- **For the Art Director**: the rear hatch is where infantry visibly go in and come out.

## Verification
- Order 4 Guards standing in front of a surfaced Transport to enter it. They walk round and board at its back.
- Unload All in the open: they appear behind it.
- Back the Transport's rear against a wall and Unload All: nobody comes out. Turn it round and unload again: they come out.

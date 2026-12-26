# 1158 — Skyhauler: Prospector and Rig slung underneath, the rest in a cargo bay; Prospector Unit Control 4

- **Date**: 2026-12-26T05:20:00Z
- **Answers**: —
- **Docs**:
  - `factions/gdo/units/skyhauler.md > Look` (new bullet "Cargo shown by what it carries") and `> Cargo` (example loads; new "At most one slung vehicle");
  - `core/art_direction.md > Drawn Size` (new exemption);
  - `factions/gdo/units/prospector.md` (UnitControlCost);
  - `factions/gdo/structures/factory.md` (Prospector line).

## What changed and why
**Cargo look** (user):
- When the Skyhauler carries a **Prospector or an Artillery Rig**, the vehicle's **body is shown underneath** it.
- **Everything else rides inside a cargo bay**, out of sight: infantry, Raptors, Twisters and Supplies.

**Drawn Size exemption.** The slung vehicle may reach past the Skyhauler's 120 × 120 Silhouette, as far as its own size needs (a Rig is 184 × 120). Designer readings:
- it is **drawn only**: aboard like any passenger, it isn't targetable and collides with nothing;
- the Skyhauler's Silhouette doesn't grow;
- the slung vehicle faces the Skyhauler's way and turns with it.

**Prospector Unit Control 3 → 4** (user). This settles how many vehicles can be slung at once.
- At 3, two Prospectors fitted the 6 places that Expanded Cargo Bay gives. At 4, they don't.
- **Only one vehicle is ever slung underneath.**
- New example loads:
  - **4 places**: a Prospector alone; a Twister + 1 infantry.
  - **6 places**: a Prospector + a Raptor, or a Prospector + 2 infantry; 2 Twisters; the Rig alone.
- This updates 1150's example loads, where the Prospector was 3.

## Implementation impact
- **Prospector UnitControlCost 4.** It is still freed when it starts deploying into an Outpost.
- **Skyhauler capacity**: no rule change. Loads that were legal under 1150 and are now illegal: 2 Prospectors, and a Prospector + 1 infantry at 4 places.
- **Rendering**: while a Prospector or Rig is aboard, draw its body under the Skyhauler, aligned with it and following its facing. It is drawn above the ground and below the Skyhauler.
- **For the Art Director**:
  - the Skyhauler needs a **cargo bay** and a way to **hold a vehicle underneath** (clamps, a cradle, or similar);
  - the Prospector's and Rig's bodies must read correctly when drawn under it, possibly as a dedicated slung pose;
  - the cargo bay's look (ramp, doors) and the markings are still open with the user.

## Verification
- **Prospector**:
  - It counts 4 Unit Control.
  - It boards an empty Skyhauler and shows hanging underneath. Nothing else boards at 4 places.
- **Two Prospectors**: with Expanded Cargo Bay, the second can't board.
- **Prospector plus a Raptor**: with Expanded Cargo Bay, a Raptor boards beside a Prospector; only the Prospector shows.
- **Inside the bay**: a Skyhauler carrying 2 Twisters shows no cargo.
- **Artillery Rig**: a Skyhauler carrying a Rig (with Expanded Cargo Bay) shows the Rig beneath it, longer than the Skyhauler.

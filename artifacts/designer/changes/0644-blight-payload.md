# 0644 — Hand of Heaven: Smite / Blight Payload toggle; Blight mechanic; Grease Pit one-off

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `systems/mechanics/blight.md` (new mechanic)
  - `factions/cults/units/hand_of_heaven.md > Payloads: Smite and Blight` (new), Placeholder stats, ObjectInterfaceState
  - `factions/cults/structures/grease_pit.md > Research > Blight Payload`, Panel
  - `systems/combat.md > Shields` (Blight exception), `systems/mechanics/energy_and_effects.md` (index)
  - Indexes: `README.md`, `factions/cults/units/README.md`, `factions/cults/structures/README.md`

## What changed and why
The user designed a toxin missile for the Hand of Heaven:
- A **toggle** between the **Smite Payload** (the normal missile) and the **Blight Payload** (names by the user), unlocked by a **Grease Pit one-off** (named Blight Payload: designer reading).
- A Blight missile does **no blast damage**; it leaves **Blight** (the toxin, named by the user) on the floor over its circle.
- **Pickup by whole shape**, computed from where objects are when it lands, then as units move over it; picked-up ground is **cleaned** (partially: a continuous layer).
- **Amount**: one tile's worth of area picked up = the patch's **remaining lifetime** X of blight time; proportionally less for less area. The patch expires X after landing everywhere.
- **One blight timer per object**: pickups **add** durations; damage per second is **constant**.
- **Who**: everyone on the ground (own units too) and **buildings**; not aircraft. **Bypasses Colonists Shields** (user) and ignores armour (designer reading): damage goes straight to HP.

## Implementation impact
- New: blight patches as a continuous ground layer (resolution the Director's choice), per-object blight timer, constant HP drain.
- Hand of Heaven panel: **R: Payload** toggle (greyed "Requires Blight Payload" until researched). Instant, keeps orders, not queueable; the payload is fixed when a missile is launched (designer reading).
- Underground objects pick nothing up; stasis pauses the timer; units inside carriers/buildings/the network pick nothing up (designer readings).
- A Blight landing reveals the Hand of Heaven to players whose objects pick up Blight at landing (designer reading).
- Placeholders: patch radius 96 su (the missile's AoE), X = 12 s, 3 HP/s; research 150 SC, BaseResearchTime 960 frames, no extra requirement.

## Verification
- Before research, R is greyed. After it, R switches to Blight; the next missile lands with no damage numbers and leaves a visible patch.
- A Militant standing in the circle at landing loses HP slowly for about 1.7 s; one walking 3 GU through the fresh patch afterwards is poisoned for about 13 s (3 HP/s), and the strip it walked over disappears from the patch while the rest remains.
- A Colonists unit picking up Blight keeps its Shields and loses HP.
- An aircraft flying over the patch is unaffected; a building inside the circle at landing is poisoned for a long time.

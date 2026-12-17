# 0813 — Psion cost: 50 Space Crystals + 150 Flux, 15 s

- **Date**: 2026-12-17T06:50:00Z
- **Answers**: —
- **Docs**: `factions/colonists/structures/bio_portal.md` (Produces); `factions/colonists/units/psion.md > Placeholder stats` (Cost)

## What changed and why
The user set the Psion to **50 Space Crystals + 150 Flux, 15 s** at the Bio Portal, for playtesting. It was 150 Space Crystals and 25 s. **It is the first unit to cost Flux**, in line with Flux being needed for psionic weaponry.

Designer arithmetic: 1 Alloy + 1 Essence → 2 Flux, each made from 1 Space Crystal. So 150 Flux is about 150 Space Crystals of raw crystals, plus the refinery chain (Alloy Furnace, Essence Refinery, Flux Reactor) and the Drones hauling between them. In practice a Psion needs the Colonists' refining economy running.

## Implementation impact
- The Psion now costs two resources. Queuing one needs and deducts both, and cancelling refunds both.
- The Bio Portal's Psion button is unavailable without enough of either resource, with the usual refusal feedback.
- Build time changes from 25 s to 15 s.

## Verification
- With 50 Space Crystals and 150 Flux, queuing a Psion deducts both. It comes out 15 s later.
- With 149 Flux, the Psion button is unavailable.
- Cancelling the queued Psion refunds 50 Space Crystals and 150 Flux.

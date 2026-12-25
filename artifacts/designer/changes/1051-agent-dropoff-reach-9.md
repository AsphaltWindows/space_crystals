# 1051 — Agent DropOffReach 8 → 9 su, so a patch flush against the hatch works

- **Date**: 2026-12-25T06:20:00Z
- **Answers**: Q0344
- **Docs**:
  - `factions/syndicate/units/agent.md` (crystal DropOffReach line; the Supplies PickUpReach/DropOffReach line)
  - `systems/mechanics/gathering.md` (Parameters: reach defaults per worker)

## What changed and why
The user chose **option B**: the Agent's **DropOffReach goes from 8 to 9 su**.

**The corner case.** A crystal patch can stand right against a Tunnel's crystal hatch (0 grid units), covering the hatch square's only outside face. The closest a round Agent (41 su across) can then get is the corner between the Tunnel's wall and the patch. There, its edge is 20.5 × (√2 − 1) ≈ 8.49 su from the hatch, just beyond 8 su. So no Agent ever delivered from such a patch; they jostled at the corner for good.

**Why 9.** A hatch built flush against a patch looks like the best spot to a player, so it must work. At 9 su, a round Agent in either corner reaches. Option C (reach measured from the hatch square's whole outline) was not taken, since it would change delivery everywhere.

**The Supplies hatch too.** The Agent's DropOffReach at the **Supplies hatch** (Side D) also goes to 9 su, as the designer recommended and the user accepted. By designer reading, a Supply Delivery Station standing flush against the Supplies hatch makes the same corner.

Both values stay placeholders.

## Implementation impact
- Agent DropOffReach: crystal hatch 8 → 9 su; Supplies hatch 8 → 9 su.
- Unchanged:
  - MiningReach (8 su);
  - Supplies PickUpReach (8 su, from the station's edge);
  - every other worker's reaches (Drone 8, Recruit 4);
  - the one-Agent-at-a-time hatch, and the rule that an Agent never counts as arrived until it is within reach.
- `gathering.md` no longer says "8 su for every worker". It gives 8 su as the default and points to each worker's own doc.
- The Director will re-measure the income rows. The design expects them to barely move; please report any row that shifts noticeably.
- No change to any unit's look.

## Verification
- **Flush patch.** Build a Tunnel with its crystal hatch flush against a patch (0 grid units) and send an Agent to mine it. It mines, walks to the corner beside the hatch, delivers, and repeats. Several Agents take turns delivering rather than jamming for good, though close patches may still lock up when oversaturated (accepted, Q0332/Q0333).
- **Supplies.** With a Supply Delivery Station flush against the Supplies hatch, an Agent picks up and delivers Supplies.
- **Income table.** The rows from 3 grid units outward stay within their targets.

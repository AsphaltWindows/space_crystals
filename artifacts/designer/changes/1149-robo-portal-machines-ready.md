# 1149 — Robo Portal machines (Drone, Observer, Transporter): design complete, ready for assets and implementation

- **Date**: 2026-12-26T02:30:00Z
- **Answers**: —
- **Docs**: no new change. This summarises `factions/colonists/units/{drone,observer,transporter}.md` as set in 1139–1148.

## What changed and why
The user considers the three Robo Portal machines done and asked for them to go to the Art Director and the Director. This entry gathers what 1139–1148 set, so each can pick them up in one place. The unit docs remain the source of truth.

**Common frame**: all three are built on the same **octahedron** and fly or hover **corner first**: one corner of the octahedron, among the four around its middle, is the nose (1141, 1146).

| | Drone | Observer | Transporter |
|---|---|---|---|
| Lore | the primary automated economic unit sent to planets to establish crystal collection and processing bases | the same frame repurposed for flight, stealth and detection | the same frame, for local unit relocation within the same combat zone, powered by its energy generator |
| Look | octahedron with **electrodes** (mining and carrying); **unfolds into the Beacon** | flying octahedron with **detection antennas** and a **cloaking field** | octahedron hovering in the air, with an **energy generator around it** |
| Domain | ground hover vehicle | air | air (hovering aircraft) |
| Silhouette | 36 × 36, turned 45° (corner first) | 36 × 36, turned 45° | 48 × 48, turned 45° |
| HP + shields, armour | 30 + 10, 0 | 30 + 10, 0 | 50 + 10, 0 |
| Sight | 6 | 7 (detection 7; 10 / 10 with Wideband Sensors) | 8 |
| Top speed, turning | 192 su/s, 720°/s | 192 su/s, 720°/s | 160 su/s, 360°/s |
| Thrust, drag | 345.6 forward, 115.2 sideways (su/s²); drag 2.4/s | same as the Drone | 288 forward, 96 sideways; drag 2.4/s |
| Cost, time | 50 Space Crystals, 10 s | 50 Space Crystals + 50 Essence, 20 s | 50 Space Crystals + 100 Essence, 25 s |
| Beacon Capacity | 1 | 1 | 2 |
| Requires | — | Relay Array | Relay Array + Fusion Core |

Refined costs are charged one for one in Space Crystals until the refineries are designed (1142).

## Implementation impact
- **Director**: implement or adjust the three machines to these values.
  - The main changes from before are the corner-first diamond Silhouettes, the per-second movement constants, the Observer's speed (112 → 192 su/s) and the Transporter's (128 → 160 su/s).
  - Also new: the Transporter's prerequisite (it now needs a Fusion Core as well) and the new costs.
- **Art Director**: all three are ready to brief.
  - **One octahedral body family**, with each machine's fittings as above.
  - The **Drone-to-Beacon unfolding**.
  - The **Observer's cloaking field**: it is always invisible to enemies.
  - The **Transporter's generator** around the frame, which makes it the largest of the three.

## Verification
- **Shape**: the three machines read as one family of octahedra flying corner first.
- **Stats**: they match the table in play: speeds, turning, toughness, sight and costs.

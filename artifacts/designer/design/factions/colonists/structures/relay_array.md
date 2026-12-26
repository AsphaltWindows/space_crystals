# Relay Array

A surface-to-surface communications facility. Carries control signals and data between Colonists assets across the surface — without it, a remotely operated machine like the Observer could neither be steered nor report what it sees (see Tech Model > Operability Principle).

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - None (Colonists buildings have no TechPrerequisites)

## Unlocks
- **Observer** production at the Robo Portal (Unit Prerequisite)
- **Transporter** production at the Robo Portal (Unit Prerequisite, together with a Fusion Core; user, 2026-12-03, 2026-12-25)

## Research
### Low-Latency Control
(user, 2026-12-14; named by the user) A **one-off**: the remotely operated machines move faster: **Observer, Transporter and Drone**, **+20% top speed** (user's placeholder, "we'll adjust the numbers later").
- How (designer reading): ForwardAcceleration and OmniDirectionalAcceleration **×1.2**, DragRatio unchanged, so top speed and acceleration both rise 20% and they handle the same; TurnRate unchanged. Observer 7 → 8.4 su/frame, Transporter 8 → 9.6, Drone 12 → 14.4 (192 → about 230 su/s; the Drone's top speed since 2026-12-16).
- **The Drone is included knowingly** (user, 2026-12-14): faster Drones don't raise a patch's maximum output (one Drone mines a patch at a time) but **lower the number of Drones needed to saturate it** (with Plasma Drills and Compact Storage, below the original number), speed up refinery feeding and hauling, and speed up Beacon deployment.
- Requires nothing. Cost: **150 Space Crystals + 150 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

### Wideband Sensors
(user, 2026-12-14; named by the user) A **one-off**: the **Observer's SightRange and DetectionRadius 7 → 10 grid units** (user's values; the two are always equal: factions/colonists/units/observer.md). Applies to existing Observers.
- Requires nothing. Cost: **100 Space Crystals + 100 Essence** (user, 2026-12-25; was the 150 Space Crystals placeholder); time: 960 frames (60 s), placeholder.

**Placeholder stats** (designer, 2026-12-07, Q0230, user's standing permission; tune in the numbers pass):
- Size **2x2**; SymmetryType AAAA; MaxHP **300**; MaxShields **50**; PointArmor **1**, FullArmor **4** (Building armor rule, n = 1 × 4 squares); SightRange **6 grid units**; Groupable true.
- Warp In: **75 Space Crystals + 50 Essence** (provisional; was 125 Space Crystals), **480 frames (30 s)** (factions/colonists/economy.md > Warp In > Constructs List; refined resources, as the Tech Model intends: user, 2026-12-25, 1122/1124).
- ObjectInterfaceState (designer reading, 2026-12-14): **Q: Low-Latency Control**, **W: Wideband Sensors** (gone once queued and once complete: core/tech_and_research.md > Research buttons), **X: Cancel Upgrade**; research queue **5** (placeholder).

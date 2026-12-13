# 0586 — Colonists Carrier: Talon support ship; rally into a container; Hangar carrier

- **Date**: 2026-12-12T18:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/carrier.md` (new)
  - `systems/mechanics/carrying.md > Hangar carrier` (new), Used by
  - `systems/controls/interface.md > Rally points on a container` (new)
  - `factions/syndicate/structures/README.md > Rally Point Behavior` (pointer)
  - `systems/mechanics/shield_regeneration_aura.md` (Used by)
  - `factions/colonists/structures/star_portal.md` (Produces, panel)
  - `factions/colonists/structures/navigation_spire.md` (Unlocks)
  - `factions/colonists/structures/README.md` (Operability table)
  - `factions/colonists/units/shield_battery.md > Overcharge` (also granted by the Carrier)
  - `factions/colonists/units/README.md`, `README.md`

## What changed and why
The Colonists' first large aircraft (user): the **Carrier**, an **unarmed hovering support ship for Talons**, from the **Star Portal**, needing a **Navigation Spire** (confirms the Star Portal as the producer of large aircraft).

**Carrying Talons:**
- Holds **6 Talons**. Talons **Enter** it in the air.
- A **Star Portal rallied on a Carrier** sends each new Talon **straight inside**, from any distance.
- **If the Carrier is full**, the Talon comes out at the portal and flies to it, boarding when there's room.

**Service aboard:** two services run **at the same time**, each on **one Talon at a time**, both free and timed.
- **Repair** goes to the damaged Talon that entered first.
- **Charging** goes first to Talons not yet Charged that are at full HP, by entry order; then to the rest, by entry order.
- A **Charged** Talon gains the **Shield Battery's Overcharge** buff **when it leaves**, with the full duration starting then.
- A Talon that entered already overcharged lets that buff expire normally and is charged like any other.

**Launch Talons** (F + click):
- **Every Talon aboard** comes out in a quick stream.
- An enemy target → Attack; a location → Attack-move.

**Other rules:**
- A passive **Shield Regeneration Aura** for own **air units**, with no stacking.
- **Destroyed**: the Talons aboard are **thrown out alive**, idle where it was.

**New shared rules:**
- **Rally points on a container** (interface.md): a rally on an own container the unit could enter sends it straight inside from any distance; otherwise it comes out and gets its default right-click on the container. The Syndicate's rally on a Tunnel is now listed as a user of it, with no change to its behaviour.
- **Hangar carrier** archetype (carrying.md): boarding in flight; follow and board when full; Launch as the way out; optional service aboard; the doc says whether passengers survive its destruction.

## Implementation impact
- New unit, new carrier archetype, new rally case (the producer checks whether its rally target is a container the unit can enter).
- Passengers being served aboard is an exception to "nothing around the carrier affects passengers".
- **Designer readings** (flagged in carrier.md):
  - only Talons board;
  - follow-when-full applies to every Enter;
  - no Unload All;
  - Bio/Heavy portal units rallied on it just follow it;
  - a charge under way completes even if a higher-priority Talon enters, and a Talon leaving mid-charge loses its progress;
  - thrown-out Talons gain Overcharge if Charged;
  - empty Launch is refused;
  - Groupable true (Launch goes to every selected Carrier);
  - the aura includes the Carrier itself;
  - in stasis, repair, charging and the aura pause, it can't launch and nothing boards (so rallied Talons come out at the portal);
  - the passenger pips show each Talon's health and Charged state.
- **Placeholders:**
  - 112x112 su, 600 HP + 400 shields, armor 2/2, sight 9, top speed 4 su/frame, Beacon 6;
  - repair 10 HP/s; charging 8 s per Talon;
  - launch interval 8 frames;
  - aura +2/s, radius 6;
  - 400 SC, 960 frames; hotkey W at the Star Portal.

## Verification
- **Production:** with a Navigation Spire, build a Carrier at the Star Portal (W). Without one, W is greyed.
- **Rally:** rally the Star Portal on the Carrier across the map. New Talons show up in its pips immediately. Once it holds 6, the next Talon comes out at the portal, flies to the Carrier and circles it until a place frees.
- **Service:**
  - Enter two damaged Talons: the first to enter is repaired first at 10 HP/s.
  - A full-HP Talon gets Charged before them (one every 8 s).
- **Launch:** Launch Talons on an enemy. All aboard stream out every 0.5 s and attack it. Charged ones show Overcharge (+50 shields) for 20 s from launch.
- **Aura:** a damaged Talon near the Carrier regenerates at 6/s. A Shield Battery next to it adds nothing more for air units.
- **Destruction:** destroy a loaded Carrier. The Talons appear idle where it died.

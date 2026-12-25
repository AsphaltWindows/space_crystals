# Agent

The Agent is the Syndicate's cyborg worker unit. Agents construct Tunnels and defensive structures on the surface, gather Space Crystals and Supplies, and deliver them to Tunnels. Agents carry a **pistol** for basic self-defense: short range, low-moderate damage, moderate reload, ground only, overall weak (user, 2026-11-24; replaces the melee attack).

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **A very microable pistol**: **most of its attack cycle in the Reload phase** (when it can move: systems/combat.md > Reloading).
- **Reasonably tough.**
- **As fast as the Grenadier** (the fastest infantry), justified by its need to **deliver resources** and **explore new locations for the Tunnel Network**.

**Lore / theme** (user, 2026-12-15): a **cyborg, exoskeleton-assisted worker**. It uses **the same exoskeleton chassis as the Grenadier** (factions/syndicate/units/grenadier.md > Lore / theme: longer-legged), in the dark Syndicate theme. Its pistol straps to the forearm and holsters in the exoskeleton (factions/syndicate/overview.md > Look (infantry kit); look only).

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HeavyInfantry

## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 100 (**settled**, user, 2026-12-16; was 75: systems/units.md > Infantry relationships > Toughness)
## PointArmor - 0 (**settled**, user, 2026-12-16; was 1: Agents and Grenadiers are very similar in toughness, no armour, more HP than the Peacekeeper: systems/units.md > Infantry relationships > Toughness)
## FullArmor - 0 (**settled**, user, 2026-12-16; was 1)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## TunnelSpaceCost - 1
## Groupable - false
## Upgrades per level - +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Combat Suits) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**; factions/syndicate/structures/forge.md > Research; its pistol gets **no weapon upgrades**: user, 2026-12-14)

## UnitBaseAttributes[HeavyInfantry]:
- MaxSpeed: **192 su/s** (3 grid units per second; tier 1, tied with the Grenadier) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)

## TurretAttributes - None

## AttackAttributes:
(Pistol; user, 2026-11-24, replacing the melee attack. Numbers are placeholders.)
- AttackType: FullyConnected (Ranged; instant hit)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **5** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot)
- Range: **2 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 3 the same day, lowered with the whole ladder; was 2, placeholder; **shorter than the Peacekeeper's and Militant's, longer than melee**: same tiers)
- MinRange: 0
- AimDuration: **0.09375 s** (3/32 s) (user, 2026-12-16; earlier notes: **most of the cycle must be Reload**: user, 2026-12-15; **whole cycle 0.875 s**: user, 2026-12-16)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.0625 s** (2/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.65625 s** (21/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

**Whole cycle 0.875 s** (user, 2026-12-16): about **5.7 damage per second** before armour. Phases above (user, 2026-12-16): three-quarters of the cycle is Reload.

## Gathering

Agents gather resources and deliver them to Tunnels. Crystal and Supply drop-offs use separate Tunnel sides (B and D respectively), so they do not block each other.

### Gathering rules (user, 2026-11-25; Q0066)
- **Gathering, Worker round trip** (systems/mechanics/gathering.md): **the job rules apply to Agents** (Last load of a patch, Interrupted mining, Other orders keep the load, Gather while carrying a load, Drop Off order, When a Gather ends), with two exceptions: Agents **share patches** (no occupancy rule), and there is **no Set Drop-off** command.
- **Which Tunnel**: the own operational Tunnel whose crystal hatch is **nearest to the Agent itself** (straight line) **when it finishes mining** (user, 2026-11-27; Q0136); a tie goes to the Tunnel with the **earlier id**. This is chosen **regardless of how many other Agents already use it**; no load balancing. It is chosen **at every return**, like the Recruit's Storage (user, 2026-11-27; replaces "chosen at the first return and kept for that Gather"), so a new Tunnel is used at once; a Tunnel lost during a return means picking the nearest again. A Drop Off order delivers to the Tunnel clicked, once.
- **The hatch** is **1 grid square** long, near the middle of its side (Tunnel > SymmetryType - ABCD). An Agent must be within DropOffReach of the hatch to deliver.
- **Hatch jams: best effort, not zero lock-ups** (user, 2026-12-23; Q0332; replaces the plan of Q0111, 2026-11-26): with many Agents on one Tunnel, lock-ups are practically guaranteed unless Agents pass through each other, and they don't (Close patches and traffic). Agents' **reasonable best effort to get unstuck is the normal 90° body-width sidestep**, with its 1 s side switch (systems/units.md > Ground Collision): "the current attempt to sidestep should be enough". A lock-up the sidestep can't clear is **accepted** and left to the player.
  - **No special mining behaviour** (user): stuck gathering Agents do **not** make way like idle units (that backstop is dropped), and no other unsticking rule is added for gathering.
  - **Lock-ups come from oversaturating a close patch** (user, 2026-12-23; Q0333: 3 of the Director's 30 test layouts lock up, all with 4 to 6 Agents on a patch 1 or 2 grid units from the hatch, where 3 Agents already saturate on paper): accepted, as built. "Who the hell is putting 6 agents on a tunnel?" Many Agents on one Tunnel only make sense when **mining at a distance**, to make up for the long walk, and then there is no logjam at the hatch. Logjams are a concern only when the Tunnel stands **really close** to its patches; as long as **3 Agents reach the full mining rate**, the player can put the Tunnel further away, and with today's faster Agents **2 grid units away (maybe even 3) shouldn't be so bad**.
  - **Freeing a lock may take more than one Agent** (user, 2026-12-23; Q0335): in one test layout (5 Agents, patch 2 grid units out facing the hatch) ordering one Agent away frees nothing and a second must go; accepted: "we shouldn't be putting so many agents on nearby patches".
  - **Two Agents at a flush patch: placing them is the player's** (user, 2026-12-25; Q0345 option A): at a patch flush against the hatch (0 grid units), an Agent can deliver from either corner between the patch and the Tunnel's wall (DropOffReach 9 su). Two Agents coming from the same side go for the **same corner**; the first mines and delivers from it without ever leaving, so the second **waits behind it, loaded, for good**, while the other corner stays empty (6.25 a second instead of row 0's 12.5). **Accepted, as built**: the player moves one Agent to the **far corner** and orders it to mine; from then on each works from its own corner and they take turns at the hatch for the full 12.5. No rule sends a blocked Agent to another spot (option B, not taken). The user: once that patch runs out, the Agents move to farther patches, where a **third Agent** is needed anyway (the table's rows from 1 grid unit out).
  - **Slightly larger hatches can be considered** (user): a hatch a little larger than 1 square (e.g. both middle squares of Side B, still with **one Agent delivering at a time**) stays an option if jams turn out too common. Not planned now; the hatch stays **1 grid square**.
- **Waiting at the hatch** (user, 2026-11-26; Q0109; replaces "within reach or as close as it can get"): an Agent **waits only once it is within reach** of the hatch, while another drops off; the first to arrive within reach delivers next. **Until it is within reach it is never "arrived"**: it keeps actively moving toward the hatch, steering around whatever is in its way (systems/units.md > Ground Collision, moving units steer around blockers), and is exempt from MovingToLocation's "blocked near the target by standing units counts as arrived" rule (systems/controls/command_behaviors.md > MovingToLocation). **It waits as long as it takes; it never gives up** (unlike the Failure rule for other orders), so a worker never silently stops with a load.
- **Search radius** (user, 2026-11-26; Q0076): when its patch runs out (or can't be reached), an Agent looks for another known patch within **6 grid units** of itself, the Drone's value (placeholder).
- **Patches under a GDO Extraction Plate** can't be mined (as for Drones). **Agents of different players** may mine the same patch.

### Space Crystals
- CarryCapacity: 50 Space Crystals per load
- MiningDuration: 64 frames (4 seconds) (user, 2026-11-26; Q0076/Q0088; was 5 s): equal to DropOffDuration
- DropOffDuration: 64 frames (4 seconds)
- Drop-off side: Tunnel Side B
- MiningReach: 8 space units — an Agent can mine once its Silhouette is within 8 su of the patch's edge (placeholder)
- DropOffReach: **9 space units** — within 9 su of the **crystal hatch** on Side B (user, 2026-12-25; Q0344 option B; was 8, placeholder). Why: a patch can stand **right against the hatch** (0 grid units), covering the hatch square's only outside face; the closest a round Agent (41 su across) can then stand is the corner between the Tunnel's wall and the patch, where its edge is 20.5 × (√2 − 1) ≈ **8.49 su** from the hatch, just beyond 8 su, so no Agent would ever deliver from that patch and they would jostle at the corner for good. A hatch built flush against a patch looks like the best spot to a player, so it must work; at 9 su a round Agent in either corner reaches.
- Patch sharing: any number of Agents may mine the same Space Crystals patch at the same time (unlike Drones, see Colonists > Drone > Patch Occupancy). The only queue in an Agent's trip is at the Tunnel's Side B.

Because a Tunnel's crystal side accepts one drop-off at a time, a Tunnel takes in at most 50 Space Crystals per 4 seconds = **12.5 Space Crystals per second**. Saturation by distance from Side B (Agent speed **3 grid units per second**, 192 su/s; recomputed 2026-12-23 at the user's request, was 1.5; trip = 4 s mining + 4 s drop-off + walking both ways; the walk is counted edge to edge, so real trips are a little shorter):

| Distance to Side B (grid units) | Trip time | Per Agent (SC/s) | Payback (100 SC) | Agents to saturate | Income with 2 Agents | 3 Agents | 4 Agents |
|---|---|---|---|---|---|---|---|
| 0 | 8.0 s | 6.25 | 16 s | 2.00 | 12.5 | 12.5 | 12.5 |
| 1 | 8.7 s | 5.77 | 17 s | 2.17 | 11.5 | 12.5 | 12.5 |
| 2 | 9.3 s | 5.36 | 19 s | 2.33 | 10.7 | 12.5 | 12.5 |
| 3 | 10.0 s | 5.00 | 20 s | 2.50 | 10.0 | 12.5 | 12.5 |
| 4 | 10.7 s | 4.69 | 21 s | 2.67 | 9.4 | 12.5 | 12.5 |
| 5 | 11.3 s | 4.41 | 23 s | 2.83 | 8.8 | 12.5 | 12.5 |
| 6 | 12.0 s | 4.17 | 24 s | 3.00 | 8.3 | 12.5 | 12.5 |
| 9 | 14.0 s | 3.57 | 28 s | 3.50 | 7.1 | 10.7 | 12.5 |
| 12 | 16.0 s | 3.12 | 32 s | 4.00 | 6.2 | 9.4 | 12.5 |

**Syndicate economy check** (user, 2026-11-25; Q0070). **Closed** (user, 2026-11-27; Q0146): automated economy testing is wrapped up ("so much of it has to do with build orders and optimizations and that would be more effectively tested by me"). These targets stay as **reference for playtests**; the Director measures nothing more against them.
- **Distance** in the table is measured **edge to edge**, from the patch's edge to the Tunnel's **crystal hatch** (the 1-square hatch on Side B), as for Drones (0107).
- **Tolerance**: ±15% on every figure, except the **12.5 Space Crystals per second ceiling per Tunnel**, which must hold exactly (hard rule: one drop-off per 4 s).
- **Targets**: the opening (the **third Agent is at work** around 0:40, i.e. 0:34–0:46, with the patch **3 GU** from the hatch; user, 2026-11-26, moved from 1 GU; Q0089: the Tunnel needn't actually reach 12.5 then); the table **from 3 GU outward** (closer rows are theoretical: with collision, Agents may need the player's help there, see Close patches below); stacked Tunnels double a field's intake; the Syndicate's one-base saturation income is the lowest of the measured factions.
- **Reference layout**: one Tunnel with its crystal hatch facing a single patch at each distance (Agents share patches, so the patch count doesn't matter). For the **stacked** check, the two Tunnels stand on **opposite sides of the field**, each hatch facing it, so every Agent's nearest Tunnel is its own (Agents deliver to the nearest Tunnel, Gathering rules).
- **Stacking is not something maps should encourage** (user, 2026-11-25): map makers shouldn't lay out fields that invite two Tunnels on one patch group. It stays allowed, with its existing costs (factions/syndicate/tunnel_area_and_space.md > Tunnel Area Non-Overlap Rule > Crystal intake and stacked Tunnels).

Rationale (user, 2026-11-26; replaces the 5 s mining rationale): the drop-off time (not carry or mining time) sets the ceiling, so lengthening it lowers the per-Tunnel ceiling while keeping the number of Agents (and Tunnel Space) needed to saturate a Tunnel low. **Mining equals drop-off (4 s / 4 s)**: 2 Agents could saturate only with no walking at all (a patch touching the hatch), and a patch lasts only a couple of minutes at full intake (1500 SC default = 30 loads), so in practice the **third Agent is always needed** once the nearest patch runs out. 3 Agents saturate out to about **6 grid units**, 4 Agents to about **12** (at today's Agent speed, 3 grid units per second; at the old 1.5 it was about 3 and 6; recomputed 2026-12-23). Agents take 15 seconds to build at the Hideout, so the Syndicate's early ramp is not instant even though its ceiling is low.

**The table is an ideal, not a promise** (user, 2026-11-26; Q0089): with collision, real income at a given distance varies a little below it (e.g., measured at the old Agent speed of 1.5 grid units per second: 3 Agents at 3 GU about 10.7 SC/s, 4 Agents about 11.8; from about 5 GU 4 Agents reached 12.5), and depends on how the player spreads Agents across patches. That variation is wanted; exactly hitting the 12.5 ceiling is not a goal. The economy check passes within ±15%.

**Close patches and traffic** (user, 2026-11-26; Q0076/Q0088): Agents **keep normal collision** while gathering (no pass-through). Very close to the hatch (0–2 grid units) they can get in each other's way and income drops. **They can lock up for good** (user, 2026-12-23; Q0332): e.g. four Agents in a block at the hatch, each walled in by the others; they stay locked until the player steps in (Hatch jams). **How far a starting Tunnel sits from its crystals is up to the map maker**, and where players build later Tunnels is their choice. A little player intervention to get Agents mining well (moving the Tunnel back, re-ordering an Agent to another patch) is acceptable, in line with the Core principle (systems/controls/behaviors.md > Core principle: predictable, not optimal).

### Supplies
- CarryCapacity: 1 Supply per trip
- PickUpDuration: 48 frames (3 seconds)
- DropOffDuration: 48 frames (3 seconds)
- Drop-off side: Tunnel Side D
- PickUpReach: 8 space units from the Supply Delivery Station's edge; DropOffReach: **9 space units** from the **Supplies hatch** on Side D (user, 2026-11-26; Q0082; placeholders, as for crystals; DropOffReach raised 8 → 9 with the crystal hatch's, user, 2026-12-25, Q0344: the same corner case when a Supply Delivery Station stands flush against the Supplies hatch)
- **Which Tunnel**: the nearest own operational Tunnel measured to its **crystal hatch**, the same measure as for crystals (user, 2026-11-26; Q0082), even though Supplies are delivered at Side D.

(user, 2026-11-25; Q0067)
- **Several Agents at one station**: any number pick up at once, as at patches.
- **When a Supply leaves the station**: when the pick-up ends. A pick-up starts only if a Supply remains that no running pick-up has claimed.
- **An empty station**: the owner gets a **notification** (notifications not designed yet), and every Agent picking up there **stands next to it indefinitely**, keeping its job, waiting for the next supply delivery.
- **Switching resources**: an Agent carrying Space Crystals that is ordered to gather Supplies goes **straight to the station**; its crystals are **lost when it picks up the Supply**: at the **end** of the pick-up, when the new load arrives. An Agent interrupted mid-pick-up keeps its crystals. The same holds the other way: a carried Supply is lost when the Agent **finishes** mining a crystal load (user, 2026-11-26; Q0082).

## Repair
(user, 2026-11-26) Agents can **repair** own **Tunnels** and **Laser Turrets**, but **not expansions**, which regenerate instead (structures/README.md > Tunnel Expansions) (right-click a damaged Laser Turret; a Tunnel's right-click stays **Enter**, so repair it with **D: Repair**, user, 2026-11-26). **Laser Turrets cost Space Crystals to repair; Tunnels are repaired for free** (user, 2026-11-26). Uses **Restoring HP, Repair** (systems/mechanics/hp_restoration.md): shared rules are there. A Tunnel's rate uses its construction time, 480 frames, at every Tier (Q0124). How an Agent reaches a pop-up turret or a Tunnel (side, reach) follows the Recruit/Field Engineer repair flow; details: Director's discretion.

## Agent ObjectInterfaceState

**Panel letters (4x3 grid)** (user, 2026-11-25; Q0068, "fine for now"): **Q** Move, **W** Build Tunnel (moved from A, 2026-11-27; user, 2026-11-26: Agents no longer build Laser Turrets, so the Construct menu of 0326 is reverted), **A** Attack (user, 2026-11-27: A is Attack on every unit, systems/controls/interface.md > CommandPanel > Standard Slot Assignments) (an enemy, or Attack Move on ground), **S** Drop Off Resources, **D** Repair (2026-11-26, matching the Recruit's panel), **X** Stop. No Hold Position or Patrol buttons. These letters replace the older ones listed below where they differ.

### DefaultState commands:
- **W: Build Tunnel** — enters AwaitingPlacement for a Tunnel (StateOnlyTransition). Ghost preview follows cursor, snapped to grid. Tinted green when valid, red when invalid. R rotates 90° clockwise, Shift+R counter-clockwise. F flips horizontally, Shift+F flips vertically. Left-click valid location confirms placement and dispatches the Agent (CommandIssuingTransition, returns to DefaultState). Escape/right-click cancels back to DefaultState.
- **S: Drop Off Resources** (letters per Panel letters above) — targeted command (CommandIssuingTransition). Requires clicking an own Tunnel. Agent walks to the appropriate side automatically (Side B for crystals, Side D for supplies). Always visible, greyed out when Agent is not carrying resources.
- **D: Repair** — targeted command (StateOnlyTransition). Left-click a damaged own Tunnel or Laser Turret to repair it (see Repair).

### Unit Commands:
- **Move** — right-click ground
- **Stop** — panel button
- **Attack** — right-click enemy unit/building (pistol, ground only)
- **Enter** — right-click own Tunnel (when not carrying resources)
- **Gather** — right-click Space Crystals patch or Supply Delivery Station
- **Drop Off Resources** — right-click own Tunnel (when carrying resources), or via panel button S
- **Build Tunnel** — via panel button A

### Right-Click Resolution:
- Space Crystals patch → Gather crystals
- Supply Delivery Station → Gather supplies
- Own Tunnel (carrying resources) → Drop off resources (auto-routes to correct side)
- Own Tunnel (not carrying resources) → Enter (also when damaged: Enter wins over Repair)
- Damaged own Laser Turret → Repair
- Enemy unit/building → Attack (pistol)
- Ground → Move

Multiple Agents can be selected simultaneously. Right-click commands are issued to all selected Agents even though the Agent is ungroupable (no shared control panel — the panel displays one Agent's interface).

## Building

Agents construct **only Tunnels** (user, 2026-11-26; 0359): Laser Turrets are ordered from a Tunnel's ExpandMenu (factions/syndicate/tunnel_menus.md). Only one Agent may construct a given Tunnel — multiple Agents cannot speed up construction.

### Tunnel Construction Flow
Uses **Construction, Builder inside** (systems/mechanics/construction.md); on completion the Agent is inside the Tunnel Network.
1. Agent receives build command and walks to the target location
2. Construction begins — the partially-built Tunnel appears at the location with the Agent inside it. The Tunnel starts at 10% HP (ConstructionHP Rule). The Agent is untargetable for the duration of construction.
3. **If construction completes**: The Tunnel becomes operational and the Agent is inside the Tunnel Network, available for redeployment from any Tunnel.
4. **If the partially-built Tunnel is destroyed**: The Agent survives and emerges at the location. The Tunnel is lost and any Supplies spent are lost.
5. **If construction is cancelled by the player**: The Agent survives and emerges at the location, same as destruction. A rubble animation plays (cosmetic only, no gameplay effect). The Supplies are refunded at the **current top price** (factions/syndicate/tunnels.md > Upgrade Costs; Q0085).

### While the Tunnel is under construction
(user, 2026-11-25; Q0061, the Director's proposals)
- **It does nothing but Cancel**: no Tunnel Space, no drop-offs, no Enter, no Expand, no Eject; the only command is X Cancel Construction (as for a Colonists building being transformed).
- **HP**: the ConstructionHP formula gives the **maximum** HP; damage taken stays (current HP rises by the same amount each frame, like the Colonists' Warp In).
- **Where the Agent comes out** on cancel or destruction: at the **centre of the footprint**, which is now free; it then idles.
- **Defeat**: the site counts as a structure (core/game_rules.md > Defeat Condition). Cancelling it when it is the player's only structure defeats them in that tick.
- **A carried load**: an Agent ordered to build while carrying crystals or Supplies **keeps its load**, in the site and in the network.
- **What enemies see**: the site, like any surface structure, but not the Agent inside it.

### Cancel Construction
While a Tunnel is under initial construction (Agent inside, not yet operational), the owning player may cancel it:
- **X: Cancel Construction**: cancels the in-progress initial build (CommandIssuingTransition). The Agent survives and emerges at the location. Supplies refunded at the current top price (factions/syndicate/tunnels.md > Upgrade Costs; Q0085). Only available while the Tunnel is under initial construction — mutually exclusive with the post-operational **X: Cancel Upgrade** command, since a Tunnel is never in both states at once.

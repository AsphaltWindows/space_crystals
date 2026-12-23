# Specter
(user, 2026-11-25; named by the user) Syndicate **bomber** carrying a **single payload**. It flies as a **Glider** (must keep moving), but **lifts off and lands vertically** through a Tier 3 Tunnel's air doors (factions/syndicate/tunnels.md > Tunnel > Look by tier).

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - Glider (with vertical lift-off and landing at the Tunnel air doors)
## Uses - **Aircraft Landing and Rearming** (systems/mechanics/aircraft_landing.md): **Vertical** landing at a Tier 3 Tunnel's air doors; **Network base** rearming (structures it lands in: own Tier 3 Tunnels, not one mid-upgrade; service: a Vault anywhere in the network). The rules below are its parameters and examples.
## Produced at - Aerospace Assembly
## TechPrerequisite - player owns at least one **Vault** and at least one **Chemical Plant** (user, 2026-11-25)

## Attack
- **A single payload**: one bomb per sortie. **Re-arming** (user, 2026-11-25, designer's reading of "requires a Vault"): it flies back and lands in any own Tunnel it can land in, i.e. a **Tier 3** Tunnel with air doors (not one mid-upgrade to Tier 3); inside the network it is re-armed, as long as the player owns a Vault **anywhere** in the network (Vault > Network-wide).
- **AoE damage**. **Role: buildings and clumps** (user, 2026-11-29; Q0218): by the AoE share rule a lone unit takes only a small share (about 10 of the 400 for a lone infantry or Peacekeeper); this is **intended**. Killing a lone unit with it takes one already badly damaged.
- **No turret** (user, 2026-11-28; Q0192; replaces "on a turret with very low range"): it drops the bomb from its base, **facing its target**, with very low range, so it must fly straight at its target and be nearly over it. It never drops on enemies it passes on a Move.
- **Can miss**: the bomb falls to a locked location, so targets can dodge (DoublyDisjointed, assumed). The **projectile travel time is relatively high**, almost all of it the **vertical fall**.
- **Out of ammo** (user, 2026-11-25): once its bomb is dropped, its default behavior is to **fly back to the nearest own Tier 3 Tunnel**, land through its air door and re-arm inside, **even if the player owns no Vault** (it then waits inside, unarmed, until a Vault exists). If there is **no Tier 3 Tunnel**, it **circles** where it is (the Glider idle behavior).
  - **Ejected unarmed while there is no Vault** (user, 2026-11-29; Q0216): it **stays out**, circling where it came out (Glider idle), instead of flying straight back in: it flies home by itself again only once a Vault exists (or when given orders). (Out of ammo after a bomb is unchanged: it still flies home even with no Vault.)
- **Attack orders and ammo** (user, 2026-11-25):
  - **Ordered to attack while unarmed**: it can't bomb, so carrying out the Attack means re-arming first. It **flies to the nearest own Tier 3 Tunnel** to re-arm. **Attack Ground is treated the same** (user, 2026-11-29; Q0216): an unarmed Specter ordered to Attack Ground flies home to re-arm first, by the same rules (entering wipes its orders; with no Tier 3 Tunnel, see below).
  - **On entering the Tunnel its orders are wiped**: the Attack and anything queued after it are dropped, and it **stays inside**. Re-arming never resumes the attack on its own.
  - **After it bombs**: if the target is **destroyed**, the Attack is done and it goes on to its next queued order. With nothing queued it is idle, and an unarmed idle Specter flies home (Out of ammo, above). If the target **survives**, the Attack order still stands. Since it is now unarmed, that means going to re-arm, so it **ignores the orders queued after the Attack** and flies home, where they are wiped.
  - Example: Attack a target, then shift-queue a Move. If the bomb kills the target, it flies the Move (unarmed; confirmed by the user), then home. If the target survives, it never flies the Move: it goes home and stays inside.
  - With **no Tier 3 Tunnel**, an unarmed Specter **ignores Attack orders** (user, 2026-11-25): it has no ammo and no way to re-arm, so the Attack is dropped and it goes on to its next queued order. With nothing queued it circles (Out of ammo, above).
    - **Taken, then dropped** (user, 2026-11-29; Q0225, replacing 0513): the order is **accepted** like any order (a plain one replaces its current orders, a Shift-queued one is added); when its turn comes, the Specter finds it has no ammo, finds nowhere to re-arm, and **gives up**: the order is dropped with the no-ammo feedback and it goes on to its next queued order. With nothing queued it **circles where it is** (Out of ammo, above).
- Like every attack that can miss, it can **Attack Ground** (systems/combat.md > AttackType > CanTargetGround).
- TargetDomain: **Ground only** (user, 2026-11-25).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette 56x56 space units; MaxHP 140; PointArmor 1, FullArmor 1; SightRange 6 grid units; TunnelSpaceCost 3.
- GliderMovement: IdleSpeed 6, MaxSpeed 11 su/frame, Acceleration 0.5, Deceleration 0.5, MaxCentripetalAcceleration 0.5; idle circle radius 1 grid unit; SeparationRadius **64** su (raised from 40, Q0148; must exceed the 56 su Silhouette).
- **Lift-off and landing**: vertical, **24 frames** each at the air door (it can be hit during both, as an air unit).
- **Upgrades per level** (designer placeholders, 2026-12-14): +40 total area Damage (Explosive Weapons; factions/syndicate/structures/chemical_plant.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Hardened Fuselages) (factions/syndicate/structures/forge.md > Research).
- Turret: **none** (Q0192; was TurnAngle 20°). Bomb: Damage **400** total over the circle; AoERadius 80 su; Range 1 grid unit; a fixed **24-frame fall** (the dodge window); **Aim 2** (was 4; short so a run lines up smoothly, designer placeholder), Firing 2, Cooldown 4.
- **Re-arming**: 160 frames inside the network with a Vault (Vault > Throughput).
- Cost: Aerospace Assembly, 200 Space Crystals, 400 frames.
- Panel: BasicCombatUnitInterfaceState plus **R: Refract** (instant; 2026-12-14; key: user, 2026-12-15, Q0271, R on every Refract unit, D staying Attack Ground's) and **F: Return to Base** (user, 2026-11-30): flies to the **nearest own Tier 3 Tunnel** (not one mid-upgrade) and lands in through its air door, where it is re-armed if the network has a Vault (systems/mechanics/aircraft_landing.md > Network base). It has **no assigned base**: Return to Base never depends on one. With no Tier 3 Tunnel it is refused.

## Refract (ability)
(user, 2026-12-14) Uses **Refract** (systems/mechanics/refract.md): an instant self-cast on a cooldown that makes the Specter **invisible** for a short time; **dropping its bomb or using another ability ends it** (the drop is its Firing phase; designer reading): it can fly in unseen, but the bomb falls from a visible Specter. **Tech gate: Refract**, researched at the Optics Lab (user, 2026-12-14; factions/syndicate/structures/optics_lab.md > Research > Refract): greyed "Requires Refract" until then. Not castable while inside the network or landing/lifting off at the air doors (it isn't flying then; designer reading; confirmed for both aircraft by the user, 2026-12-14, Q0263). Duration **4 s**, cooldown **30 s**, the same for every Refract unit (user, 2026-12-23; systems/mechanics/refract.md > Rules; was 5 s); hotkey **R** (instant; Q0271: R on every Refract unit; this line said D before, stale).

## Looks
(user, 2026-11-29; Q0220; placeholders until the art pass)
- **The falling bomb**: everyone who sees it sees it fall; **its owner** also sees a **marker on its landing spot** while it falls. **Enemies don't see where it was aimed** (no marker for them).
- **Descent and lift-off at an air door**: shrinking and fading as it goes down (growing as it rises) is acceptable, **not required**.
- **Ammo**: shown as for every aircraft with ammo (systems/controls/hud.md > Ammo display).

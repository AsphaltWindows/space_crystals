# Bastion

(Named by the user, 2026-11-28.)

(user, 2026-11-28) The Cults' **heavy front-line vehicle**: a **Garrison on treads**. It has **no weapon of its own**; up to 4 infantry ride inside and **fire out of it, even while it moves**. Slow, with high HP and moderate armor, it carries the Cults' infantry into the fight protected.

**Lore** (user, 2026-12-24; lore, not its gameplay use): for the Cults, the Bastion is an **assault vehicle** used to **draw the opponents' fire** and to **support a hybrid infantry-armour advance**.

**Look** (user, 2026-12-24, for the Art Director; **look only**):
- A **large, fortified treaded vehicle** with a **Garrison gun nest** mounted on top: what normally sits on top of a Garrison (factions/cults/structures/garrison.md: a reinforced dirt hill with the gun nest on top of it).
- **Armour**: **multiple layers of metal sheets, haphazardly brazed on**, protecting the **frame that holds the gun nest** and the **driver**.
- **Driver**: sits at the **front**, in a **truck cockpit** reinforced the same way.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - TrackedVehicle (turns in place; **directional armor** and **crushes enemy Light Infantry**, as every tracked vehicle: systems/units.md; user, 2026-11-28)
## Produced at - Junkyard (consumes **1 Recruit**, its driver: user, 2026-12-24; was 4, designer placeholder; **Unit Control cost 1**, one per Recruit: user, 2026-12-24, "it's very expensive"; for the Cults the Unit Control total is display only: factions/cults/overview.md > Unit Control)
## TechPrerequisite - player owns at least one **Grease Pit** (user, 2026-11-28; core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)
## TurretAttributes - None
## AttackAttributes - None (only its occupants fire)

## Garrisoning
Uses **Garrisoning, Garrison vehicle** (systems/mechanics/garrisoning.md), with the Cults Garrison's occupant rules (user, 2026-11-28):
- **Capacity 4** (user, 2026-12-24: kept). **Who**: Recruits, Militants, Gunners, Disciples, and Disciples' illusions (as the Garrison).
- **Weapons inside**: a **Recruit** fires the **Militant's** attack; **Militants and Gunners** fire their own, with **+1 grid unit of Range** (**+1.84375** with the centre compensation, below); **Disciples and illusions don't fire** (sheltered only).
- **Occupants fire while it moves** (user, 2026-11-28).
- **Range** is measured from the Bastion's **centre** (user, 2026-12-15; was its edge; systems/mechanics/garrisoning.md). **Its range bonus includes a compensation** (user, 2026-12-15): **+1.84375 grid units** for Militants and Gunners (118 su: the old +1, plus 54 su, half its **108 su** width; recalculated by the same rule, designer arithmetic, 2026-12-24, when its size became 160 × 108; was +1.4375 at 56 su wide), so straight out of its sides they reach as far as they did when Range was measured from its edge (out of its front and back about 0.3 GU less, its length being 160 su). A **Recruit** gets the **compensation only**, **+0.84375 grid units** (54 su; was +0.4375), as Recruits in the Cults Garrison get theirs (designer reading, following the user's Garrison decision).
- **Protection**: occupants can't be targeted and take no damage while it stands; no abilities from inside.
- **Entering**: right-click the Bastion with eligible infantry (Enter); they walk to it and board.
- **Leaving**: **F: Eject All**: everyone comes out at once around it.
- **Destroyed** (user, 2026-11-28): **everyone inside comes out alive**, all at once, **where the vehicle stood** (spread over the area it occupied).
- **Sight**: occupants see with the Bastion's SightRange.

## Detector
(user, 2026-12-13) The Bastion is a **detector** (systems/mechanics/stealth_and_detection.md > Detection), **always**, whether or not anyone is inside (user, option a): hidden enemy objects inside its **DetectionRadius** become visible and targetable to its owner. **DetectionRadius 6 grid units** (user, 2026-12-24: equal to its SightRange of 6; was 5, designer placeholder).

**Placeholder stats** (designer, 2026-11-28, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Welded Armor) (factions/cults/structures/grease_pit.md > Research).
- Silhouette **160x108 su** (length x width; user, 2026-12-24: first 160 × 120, then "a little narrower"; was 72x56; a rectangle, designer reading; area ×30.2 a light infantry unit; needs two-tile gaps); MaxHP **750** (user, 2026-12-24; was 600); PointArmor **0**, FullArmor **0** (user, 2026-12-24: briefly 2; was 3; like the Prayer-mobile, its toughness is all in HP); SightRange **6 grid units** (user, 2026-12-24: kept); Groupable true.
- SpeedTurnRadiusMovement: MaxSpeed **160 su/s** (user, 2026-12-24, revised: top speeds **160 minimum**, the Subterranean Transport and Hand of Heaven **192**; their effective speeds are to be told apart by the turning law, not by top speed (systems/units.md > Treaded vehicle relationships); first set to 128; treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 3.5 su/frame at 16 fps, 56 su/s; the other movement values here are still the old per-frame ones at 16 fps) (Hand of Heaven: 5); Acceleration **about 106.7 su/s²** (top speed in **1.5 s**, heavy like the Artillery Rig); Deceleration **320 su/s²** (stops in **0.5 s**) (designer's proposals, accepted by the user, 2026-12-24; were 0.3 and 1 su/frame² at 16 fps); **treads 30 su wide each**, flush with the sides of its 108 su body, so **TrackWidth 78 su** (user, 2026-12-24; briefly 24 su treads; at 120 wide TrackWidth 90 and about 140° per second; was 40): under law F (systems/units.md > SpeedTurnRadiusMovement) it **spins at about 109° per second** when stopped (Length ÷ TrackWidth ≈ 2.05), none at full speed; ReverseMaxSpeed **160 su/s**, equal to MaxSpeed (the treaded default, accepted by the user, 2026-12-24; was 1.75 su/frame at 16 fps).
- Cost: Junkyard, **1 Recruit + 400 Space Crystals** (user, 2026-12-24: "1 recruit cost and high crystal cost"; was 4 Recruits + 250), **15 s** (user, 2026-12-24; was 30 s); hotkey **R** at the Junkyard (greyed "Requires a Grease Pit" until one stands).
- Panel: BasicCombatUnitInterfaceState without attack commands (Q Move, W Reverse, E Hold Position, X Stop), plus **F: Eject All**. Right-click: as a vehicle without an attack; own eligible infantry right-clicking it → Enter.

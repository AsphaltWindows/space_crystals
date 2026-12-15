# Q0273 — Which turret units aim with their hull, and which of them pursue?

- **Date**: 2026-12-15T13:21:27Z
- **Blocking**: no — proceeding on assumption: option 3 below (every turret unit whose base turns in place turns its hull to a target in Range but out of its arc, as the game does today; all of them follow pursuit braking but the Hand of Heaven).
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 4: units that aim with their hull; Pursuit braking); `factions/colonists/units/lancer.md` (TurretAttributes; How close it fights); `factions/cults/units/hand_of_heaven.md`

## Question
Step 4 defines the units that aim with their hull as turret units whose turret barely turns and whose base turns in place, names the Hand of Heaven as the one today, and pursuit braking leaves them out. Five other turret units now have a base that turns in place: which of them aim with their hull, and which follow pursuit braking?

## Context
The five: the Lancer (hover, 30° turret), the Laser Battery (tracked, 30° while mobile), the Demolisher (tracked, 60°), the Warden (hover, 360°) and the Artillery Rig (tracked, 360°). The game has treated all of them as aiming with their hull: with a target in Range but out of their arc, they stop and turn the hull to it (for the two with a full turn it never happens). Implementing pursuit braking (0672), whose list names the Lancer, the Demolisher and the Warden as pursuers, we first made the Hand of Heaven the only one, as step 4 names it. Then the Laser Battery, attacking a Factory, drove alongside it, the Factory's centre out of its narrow arc, and gave up the attack without a shot: the ordinary rule moves it on toward the target, and its way ends beside the building. The Lancer's TurretAttributes say its hull turns to aim; its "How close it fights" note puts it under pursuit braking.

## Options
1. **Only the Hand of Heaven aims with its hull**; the five follow the ordinary rule and pursue. A narrow-arc unit attacking a building can end beside it, out of its arc, and give up, unless a rule is added (for example: turning in place when it can come no closer).
2. **All six aim with their hull** (the game until now), and pursuit braking leaves them all out: the Lancer, the Demolisher and the Warden don't follow a fleeing target, against its list.
3. **(The assumption)** All six turn their hull to a target in Range but out of their arc, as today; **all but the Hand of Heaven follow pursuit braking** while the target is in their arc. Attacks on buildings work as today; the Lancer turns to aim, as its TurretAttributes say, and follows a fleeing target.

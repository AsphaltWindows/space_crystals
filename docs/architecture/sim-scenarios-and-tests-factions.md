# Sim scenarios and tests — Scenario tests for the factions' features

Read this when you write or find a sim test of a Cults, Syndicate or GDO feature, upgrades, game end or determinism.

- **Cults construction tests** are `crates/sim/tests/cults_construction/` (`flow.rs`: four Recruits in 5 s paid
  once, five from one side spread along the wall, two at twice the rate, one alone, a Shift chain, builders pulled off
  and back by Assist, the right-click; `refunds.rs`: two of three re-ordered and then the third, killed, after the
  start, a queued building its last holder drops, X, the queued building after X; `footprint.rs`: nine Recruits under a
  Hall walk off and it starts, a site waiting for one walking off its middle, an enemy and an own Recruit not on the
  order each failing it, refunded once, a Recruit holding it queued holding it back until it walks off, and the design's
  Verification, a Hall Shift-placed over a builder's spot at a Storage; `gate.rs`: the Armory's Storage, Shift-clicks
  each paid, Assist's refusals, a Hall flush against the edge and in a corner taken; `crowds.rs`: twenty-four on a
  Storage; `hall.rs`: a built Hall's lineage, Halls built flush against the edge (70%: 14 Recruits, 549 ticks each) and
  in a corner (49%: 9, 784 ticks), gatherers taken off and back), each tick checking a frame per builder at work.
  `sim/spot_work/tests.rs` (test defs): the wall full and those waiting further out moving in, oblong ABAC footprints, 2
  × 3 and 2 × 4, at four rotations, and a walk ended on the footprint looking again; `placement/wall/tests.rs` the wall,
  its search and the way round; `spot_work/tests.rs` the claim and the reach.
- **Repair tests** are `crates/sim/tests/repair/` (`rates`: one to four Recruits on an Armory, linear, a
  crystal every 3 HP, each object by its own terms; `bank`: the bank running out, the queued orders going on, a Repair
  given with no crystals; `agents`: a Tunnel for free at Tiers 1 and 2, a Laser Turret lowered and raised, one left
  neutral; `refusals`: the gate's; `regeneration`: a Hideout to full in 100 s, under AoE fire, none once its Tunnel is
  gone, none for a turret), `sim/repairs/tests.rs` (test defs: a vehicle followed as it drives off, a glider refused by
  its movement), `repair/tests.rs` (the terms, who repairs what, the payment's steps) and `tests/default_order.rs`'s
  Repair rows. In the client: `command_ui/resolution/tests/repair.rs` (the right-click and D as data),
  `tests/commands/recruit_ui/repairing.rs` (a Storage repaired by a right-click, an Armory entered by one and repaired
  by D, D Inactive at full HP) and `tests/commands/agent_ui/repairing.rs` (a turret repaired, a Tunnel entered by a
  right-click and repaired by D, an expansion refused).
- **Beacon Deployment tests** are `crates/sim/tests/deploy/` (the walk to the footprint's centre and the
  start on arrival, the 3 s, the HP from 20 to 120 and damage carried through, Beacon Capacity 10/10 to
  9/10 to 9/15 and a cancel to 11/10, the cancel's fractions of HP and Shields and its place, the
  Drone's Shields kept as it starts, the load lost or returned, defeat, a destruction, the footprint
  claimed, auto-targeting taking the footprint, Shift, a save and a replay; in modules by topic: `arrival`, `cancel`,
  `loads`, `beacon`, `saves`) and `crates/sim/tests/deploy_gate/` (one
  Drone per Deploy; the gate on what the player knows, remembered buildings, hidden units and never-explored ground;
  failures on arrival for a structure, a unit of either player, a patch, a Drone walled off, and a Drone blocked
  while overlapping that deploys; only Cancel on a deploying Beacon; the reservations and
  `Sim::pending_builds`; a fuzz of the gate and the arrival; in modules by topic: `gate`, `arrival`,
  `pending`, `fuzz`). Unit tests: `deploy.rs`'s, `placement/tests/`
  (reservations, `Mode::Known`) and `transform/tests.rs` (the load hashed).
- **The Colonists' costs' tests** (*Economy > Prices*) are `crates/sim/tests/colonist_costs.rs` (in `sim_gdo_colonists`,
  on the built-in rules, the refined resources charged as Space Crystals: the Bio Portal's V for 100, a Psion for 200, a
  Fusion Core's Warp In for 150 and its cancel's 112, research levels and one-offs at their sums, the Demolisher's 25 s,
  the Transporter's Relay Array and Fusion Core, the defences for Space Crystals alone) and
  `crates/sim/tests/rules/refined_costs.rs` (in the `rules` program, `ColonistsRules::refined_as_crystals` off: each
  resource deducted, the first one short refusing, a Warp In's cancel refunding 75% of each and a portal upgrade's all
  of it in its own resource, a Shield Battery's Essence back from a destroyed portal, a Warden's Alloys from a cancel).
  The client's are `command_ui/interface/tests/colonist_costs.rs` (a greyed Warp In and research, their hints giving
  what they charge and what the banks lack) and `hud/info_panel/hint.rs`'s (a price in several resources).
- **The Colonists' tech buildings' tests** are `crates/sim/tests/tech_buildings.rs` (in `sim_gdo_colonists`: from an
  established Beacon, each of the six warps in for its cost over its WarpInTime, its HP and Shields rising, on the
  footprint the Warp In derives, and stands with its stats; a Beacon that can't pay warps nothing) and the golden
  `colonists_tech_buildings`. The stat blocks are `defs/colonists/structures/<building>.rs`'s unit tests.
- **The Skysling's tests** are `crates/sim/tests/skysling.rs` (in `sim_gdo_colonists`: the Beacon's Warp In is refused
  without an Exophysics Engine and, with one, takes 150 Space Crystals over 25 s, the HP and Shields rising from
  the Beacon's; a salvo's five homing missiles 0.125 s apart every 2 s at the nearest aircraft, 8 before armour
  each; a ground unit and an aircraft beyond 7 grid units are left alone) and the golden `colonists_skysling` (a Beacon
  warps in an Exophysics Engine, another a Skysling, which shoots down an enemy Dragonfly). The client's are in
  `tests/commands/colonists/warp_in.rs` (the Warp In (Advanced) menu's Skysling greyed without an Engine and live with
- **The Plasma Turret's tests** are `crates/sim/tests/plasma_turret.rs` (in `sim_gdo_colonists`: the Beacon's Warp In is
  refused without a Fusion Core and, with one, takes 150 Space Crystals over 25 s, the HP and Shields rising from
  the Beacon's; a hit of 20 before armour at the end of each Firing, every 1.25 s, on the nearest ground unit within
  6 grid units; it keeps its target while a nearer unit comes; an aircraft and a ground unit beyond range are left
  alone) and the golden `colonists_plasma_turret` (a Beacon warps in a Fusion Core, another a Plasma Turret, which
  shoots down an enemy Peacekeeper walking into its range). The client's are in `tests/commands/colonists/warp_in.rs`
  (the Warp In (Advanced) menu's Plasma Turret greyed without a Fusion Core and live with one; its empty command
  panel) and its kind's unit test (the shot is a streak). The stat block is
  `defs/colonists/structures/plasma_turret.rs`'s unit test.
- **The Star Portal's and the Talon's tests** are `crates/sim/tests/talon.rs` (in `sim_gdo_colonists`: a Heavy Portal's
  V costs its 100 Essence, charged as 100 Space Crystals, and 40 s, it trains nothing meanwhile and then is a Star
  Portal in place; no Warp In; a Talon trained there costs 175 over 25 s and leaves the doorway flying; its bolts hit a
  ground unit and an aircraft for 8, 0.625 s apart, never missing; its full-speed turn radius is about 300 su; on Hold
  it circles and fires only at what comes into range; an idle one circles 96 su from its orbit, a Sparrow 64) and the
  golden `colonists_star_portal` (a Heavy Portal upgrades to a Star Portal and trains a Talon, which shoots down an
  enemy Dragonfly). The client's are the Heavy Portal's panel (its V live) in `tests/commands/portals.rs`, the panel
  tests in `command_ui/interface/tests/colonists.rs` and the Talon's kind's unit test (the shot is a streak). The stat
  blocks are `defs/colonists/structures/star_portal.rs`'s and `defs/colonists/units/talon.rs`'s unit tests. The Talon
  gives its own idle circle (1.5 grid units).
- **The Demolisher's tests** are `crates/sim/tests/demolisher.rs` (in `sim_gdo_colonists`: the Heavy Portal's R needs a
  Structural Analyzer, costs 100 Space Crystals and 150 Alloys, charged as 250 Space Crystals, over 25 s; a new one has
  250 HP and 20 Shields and takes a hit whole; its selection and collision box is 128 × 80 su; its hits on one target
  climb 2, 4, 6 … and start again on a switch; it out-ranges the static turrets on level ground and on the same high
  ground; moved onto a Rocketman Bunker's diagonal it out-ranges the Rocketmen, while head-on it coasts into their reach
  and they trade fire; the uphill case, pinned as built, is the open question's), its movement in
  `tests/tracked/numbers.rs` (in `sim_movement`: a half turn in place in about 1.1 s, top speed both ways in about
  1.0 s, a stop from it in about 0.5 s over about 40 su), its beam's 30 hits and Energy Weapons in
  `combat/ramp/tests.rs`, and the golden `colonists_demolisher` (one trained, ordered to attack a turret beyond the
  turret's range, destroys it unhurt). The client's are the Heavy Portal's panel (its R greyed without
  an Analyzer, live with one) in `tests/commands/portals.rs`, the panel tests in
  `command_ui/interface/tests/colonists.rs` and the kind's panel. The stat block is
  `defs/colonists/units/demolisher.rs`'s unit test.
- **The Psion's tests** are `crates/sim/tests/psion.rs` (in `sim_gdo_colonists`: the Bio Portal's E needs a Psionic
  Amplifier and trains it for its 50 Essence and 150 Flux, charged as 200 Space Crystals, over 15 s, refuses it with
  199, and refunds them on a cancel and when the portal is destroyed; its stat block; ordered to attack an enemy ground
  unit it walks up and strikes in melee, one hit a second, harder and slower than the Legionnaire (Sabre)'s; it never
  strikes an aircraft). The client's are the Bio Portal's panel (its E greyed without an Amplifier, live with one;
  greyed with one but 199 Space Crystals, where E gives `NO_CRYSTALS_TEXT` and its hint what it charges and what the
  bank lacks) in `tests/commands/portals.rs` and the panel tests in `command_ui/interface/tests/colonists.rs`. The stat
  block is `defs/colonists/units/psion.rs`'s unit test. Its golden is `colonists_psion`
  (`crates/sim/tests/golden/colonists.rs`: a Psion trained, Disabling an enemy Raptor, a Phase Anchor and its Phase
  Shift, a Preservation (granted its research, cast once the Disable's 50 energy has come back to 75) with orders queued
  around it, and a melee fight). The energy tests (Disable's cost with no cooldown, Preservation's gate and cost,
  Psionic Resonance's +50 pool, a queued Disable without energy dropped) end `crates/sim/tests/psion.rs`; the client's
  are `command_ui/interface/tests/psion.rs`.
- **The Warden's tests** are `crates/sim/tests/warden.rs` (in `sim_gdo_colonists`: the Heavy Portal's E needs an
  Exophysics Engine, costs 175 Space Crystals and 50 Alloys, charged as 225 Space Crystals, over 20 s, is refused with
  224, and a cancel refunds them; it reaches top speed and stops within a dozen frames, and its hull and its 360° turret
  turn about 8° a frame; a torpedo hits a hovering aircraft without hurting the ground units under its burst, and a
  flying one dodges it; a slow torpedo at a ground unit that does not home, so a moving unit sidesteps it, and blasts 48
  su round; Attack Ground fires a torpedo at a point; none at a target inside 1 grid unit) and the golden
  `colonists_warden` (one trained shoots down a Dragonfly and blasts a Peacekeeper with its torpedoes). The client's are
  the Heavy Portal's panel (its E greyed without an Exophysics Engine, live with one) in `tests/commands/portals.rs`,
  the Warden's panel (D, Attack Ground, no Reverse) in `command_ui/interface/tests/colonists.rs` and a right-click on an
  aircraft or a ground unit giving an Attack in `command_ui/resolution/tests.rs`. The stat block is
  `defs/colonists/units/warden.rs`'s unit test.
- **The Shield Battery's tests** are `crates/sim/tests/shield_battery.rs` (in `sim_gdo_colonists`: the Heavy Portal's W
  needs both a Fusion Core and a Structural Analyzer, costs 100 Space Crystals and 100 Essence, charged as 200 Space
  Crystals, over 30 s (`shield_battery/cost.rs`: refused with 199, refunded on a cancel and on the portal's
  destruction); its energy; Overcharge on an own unit for 50 energy, +50 Shields for 20 s, and from out of range an
  order that drives into range; the Regeneration Field adding its bonus to the Shields' regeneration of its owner's
  ground units and buildings round it, passive, spending no energy; a Stasis Shield holding an enemy unit 8 s, refused
  on a building and on a unit in stasis; `shield_battery/cabin.rs`: its cabin, which turns at 180° a second to face
  the target before a cast goes off, once its line crosses the target's shape, the Battery driving on and paying the
  energy at the cast, an out-of-range cast driving in and waiting for it, the field whichever way it faces, and the
  Transporter's and the Prayer-mobile's casts still at once) and the golden `colonists_shield_battery` (Overcharge
  on a Lancer under fire, the field passive throughout, then a Stasis Shield on an enemy). The client's are the Heavy
  Portal's panel (its W greyed with one of the two buildings, live with both, greyed for want of Space Crystals, its
  hint giving what it charges and what the bank lacks) in `tests/commands/portals.rs`, the Shield Battery's panel (R
  and F awaiting a unit target, D empty) in `command_ui/interface/tests/colonists.rs`, the two refusal texts in
  `command_ui/feedback.rs`'s tests, and its cabin drawn turning on its hull in `tests/client/visuals/kinds.rs`. The
  stat block is `defs/colonists/units/shield_battery.rs`'s unit test.
- **The Observer's tests** are `crates/sim/tests/observer.rs` (in `sim_gdo_colonists`: W refused without a Relay Array
  and trained with one, for 50 Space Crystals and 50 Essence, charged as 100 Space Crystals, over 20 s; it flies to the
  rally point; an enemy cannot target it; it reveals a hidden enemy mine within 10 grid units and loses it on leaving).
  The client's are in `tests/commands/portals.rs`.
- **The Transporter's tests** are `crates/sim/tests/transporter.rs` (in `sim_gdo_colonists`: E refused without a Relay
  Array and trained with one, a Fusion Core standing, for 50 Space Crystals and 100 Essence, charged as 150 Space
  Crystals, over 25 s; its 200 energy, 50 at the start, 0.75 a second; a Transport of a Drone for 25, frozen 1 s,
  arriving beside it; a target costing 50 refused at 40 energy; two Transporters transporting each other). The client's
  are in `tests/commands/portals.rs` (E greyed without a Relay Array, and with one alone, without a Fusion Core) and the
  panel tests (F starts the targeting).
  one; its empty command panel). The stat block is `defs/colonists/structures/skysling.rs`'s unit test.
- **The Carrier's tests** are `crates/sim/tests/carrier.rs` (in `sim_gdo_colonists`: trained at the Star Portal with a Navigation Spire; Talons only, boarding it in the air from any distance, following it while it is full or in stasis; no Unload All; thrown out alive when it is destroyed). Its golden is `colonists_carrier` (`crates/sim/tests/golden/colonists.rs`: two Talons delivered aboard by the rally and two that Enter it, charged and repaired aboard in entry order, Launch Talons on a Raptor and the re-entry, a launch on a Peacekeeper that stops as it leaves sight, the Shield Regeneration Aura's gain, and the Carrier destroyed, throwing out its Talons overcharged).
- **The Heavy Portal's tests** are `crates/sim/tests/heavy_portal.rs` (in `sim_gdo_colonists`: the Bio Portal's V needs
  an empty queue and costs its 100 Alloys, charged as 100 Space Crystals; during the upgrade it trains nothing and X
  refunds; the upgrade keeps the damage, the rally point and the place; the bank pays for one of two portals; a Heavy
  Portal is not warped in and trains no infantry) and the golden `colonists_heavy_portal`. The client's are in
  `tests/commands/portals.rs` (the Bio Portal's V live, greyed with a unit queued, sent for every selected portal;
  production greyed and X Cancel Upgrade during an upgrade; the Heavy Portal's panel: the Lancer's Q live and greyed
  without the crystals, the other vehicles Planned; the InfoPanel's `Upgrading to Heavy Portal` line). The stat block is
  `defs/colonists/structures/heavy_portal.rs`'s unit test.
- **The Lancer's tests** are `crates/sim/tests/lancer.rs` (in `sim_gdo_colonists`: the Heavy Portal trains it for 125
  Space Crystals over 15 s; its hit is 9, 6 and 3 at a gap of 0, 2 and 4 grid units (one less against PointArmor 1); an
  Attack on an aircraft and an Attack Ground are refused; a target outside its arc turns its hull at the HoverVehicle's
  TurnRate, then it fires; a Lancer sliding past a target turns as it slides; top speed 10 su a frame, half on Rugged;
  an Attack from 8 grid units stops it at its Range for MinDamage; next to its target it fires for up to 9, no backing
  off) and the golden `colonists_lancer` (a Heavy Portal trains a Lancer, which duels a Cults Seeker). The client's are
  in `tests/commands/portals.rs` (the Heavy Portal's Q live), `command_ui/interface/tests/colonists.rs` (its panel has
  no D) and `combat_effects/beams.rs` (its held beam). The stat block is `defs/colonists/units/lancer.rs`'s unit test.
- **The Slinger's tests** are `crates/sim/tests/slinger.rs` (in `sim_gdo_colonists`: the Bio Portal refuses it without
  an Exophysics Engine and trains it with one for its cost and time; a salvo's three homing missiles a tick apart every
  32 ticks, each 6 less a GDO Dragonfly's PointArmor 1; the rest of a salvo wasted on a dead target; each form takes
  only its own targets, by order and by itself; a converted Slinger shoots as a Legionnaire (Rifle) does; a weapon keeps
  its reload across two Converts) and the golden `colonists_slinger`. The stat blocks are
  `defs/colonists/units/slinger_{missile,rifle}.rs`'s unit tests.
- **Agent-built Tunnel tests** are `crates/sim/tests/builds/`, under `check_sites` (each site's worker held
  in it and nowhere else) after every tick: `flow` (the order paid at once, the site's HP and completion, the network
  and an Eject, the site's one command, the load kept, what enemies see and target, a cancel, a destruction, the
  defeat), `price` (verification, the refusal, every refund, a price of 0, and the books: a property test over
  random orders, Shift-queues, cancels and replacements, with a fixed seed list it also plays Tunnel
  1's expansions, its Laser Turrets among them (an Agent's turret Builds), and
  balances both banks every tick by `testing::build_order::Books` and `testing::syndicate::SupplyBooks`, each refund
  counted in its own resource by `build_order::refund_in`) and `rules` (the overlap rule by knowledge and by truth, the
  Drillable area, the design's hidden expansions for the three factions, a unit on the site, the lingering ghosts'
  reservations). Unit tests: `construction/site.rs`'s (the maximum, who builds what).
- **Losing Tunnel tests** are `crates/sim/tests/losing_tunnels/`, under `check` (no reference dangles,
  each site's worker is held in it, and only a neutral expansion decays) after every tick: `neutral` (the only Tunnel
  falling in combat: the Hideout neutral, seen and remembered by the enemy, the defeat, the Agents neutral, the network
  destroyed, 4 HP a second and the death in the 1600th tick; one of two Tunnels: work lost, the queue refunded, the
  infantry inside kept), `stranded` (the vehicles at the last Tier 2 Tunnel, a site is no exit, the free rebuild with a
  debug-spawned Barracks), `attack` (auto-targeting and the right-click leave it, an explicit Attack hits it) and
  `reclaim` (at completion and never while a site, the enemy's view and the events of the tick, an enemy reclaiming
  and the old owner's record, partial cover blocking cells and taking Tunnel Space) and `saves` (saves at every
  stage, the replay, the decay hashed and saved only while set). Unit tests: `sim/tunnels.rs`'s
  (the decay's arithmetic). In the client, `crates/game/tests/fog_memory/neutral.rs` (the neutral colour, the falling
  HP bar, the record out of sight).
- **Expansion tests** are `crates/sim/tests/expansions/`, under O1 after every tick: `placing` (the expansion method by
  knowledge and by truth, the design's units), `building` (paid at the click, Tunnel Space, 25 s with the damage
  kept, the second Hideout training, one operation, Eject meanwhile), `cancelling` (150 of 200 by either X, the site
  gone otherwise) and `hidden` (the enemy sees nothing; a Warp In over it red at once). The test kinds of another cost
  or Tier Requirement are `sim/expansions/tests.rs` (only a unit test can change a def), the ExpandMenu's list
  `defs/syndicate/tests.rs` (against the Tech Tree table). In the client, `command_ui/interface/tests/expansions.rs`
  (the menu's letters and greying, the placement, the clamp) and `crates/game/tests/commands/expansions.rs` (W, the
  ghost, the click, the bank, the operation and both X's).
- **Vehicle Assembly tests** are `crates/sim/tests/vehicle_assembly/`, under the invariants and the held store's checks
  after every tick: `building` (refused at Tier 1 and without a Chemical Plant, 250 and 30 s from 10% of its HP,
  its armour's share of a blast and its 1% a second), `production` (the Bike into the network for 125 in 15 s,
  Tunnel Space 2 at the start, held at 0% for it, and the rallies of the design), `exit` (out of Side A facing out in
  the four orientations, refused at Tier 1, five out one by one by a rally, five ejected two abreast and sent on, five
  ejected with no order stalling after two, a reading for the Director, and back in through the entry path), `mortar`
  (the area rule over a group, a dodge, Attack Ground and ground only, the 40° turret and the hull, a target in range
  far out of the arc fired at once it will stay in the arc at rest, from beside it within its own blast at 60° and 90°,
  and one inside the turning circle met out of the arc and given up, readings, and no crushing) and `saves`. The 72 × 48
  box of the design is `sim/network/tests.rs`'s (a test def). In the client, `command_ui/interface/tests/syndicate.rs`
  (the VA's Q, W, E, R, X and C) and the ExpandMenu's tests above (its A, greyed by tier and by the Chemical Plant).
- **Factory tests** are `crates/sim/tests/factory/`, under the invariants: `buildings` (each of the
  three refused without the one before it, its frames, the Industrial Powerplant's +60 in the Power summary),
  `production` (both vehicles at their cost and time, Unit Control reserved at the start, the Twister's Supply, no
  Prospector or Artillery Rig yet), `exit` (the default rally point in every orientation, five Raptors out of side B
  facing out with no overlap), `parking` (at the Factory, and the stall with the point cleared), `raptor` (a
  running Peacekeeper hit from Range 6 every 32 frames, the turret tracking while the hull drives and turns) with
  `raptor::close_range` (question cases: a target inside its turning circle that it repositions from and
  kills; where it gave it up before; Attack Ground refused), `twister` (a Sparrow
  behind it shot down, the turret turned round; an Attack on a Peacekeeper refused); with
  `sim/producers/tests.rs` (exit spot for a 64 × 48 box) and, in the client,
  `crates/game/tests/commands/factory.rs`.
- **Air door tests** are `crates/sim/tests/air_doors/`, under the invariants and the held store's
  checks after every tick: `building` (the Forge and the Aerospace Assembly, each refused a tier lower and without its
  prerequisite, their prices, frames and armour), `production` (the Phantom into the network behind an Optics Lab,
  and its rally's auto-eject by the air exit door, its 1 s rise holding still), `out` (the two lanes: five
  Phantoms one every 16 ticks while Guards walk out of Side A, two rising at once, a rising one hit as an air target),
  `entering` (a right-click's Enter by the air entry door, the descent hit as an air target, the door's rate, an
  order or a lost Tunnel during it), `tiers` (each tier's refusals and right-clicks for a Guard, a Bike and a
  Phantom, an upgrade to Tier 3 admitting none until it completes, the aircraft stranded), `edge` (a Tier 3 Tunnel
  against each edge), `phantom` (its laser on a Peacekeeper and a Sparrow) and `saves` (mid-rise and mid-descent, and
  the replay). A door's offset tuned past the map's edge is `tests/rules.rs`'s, the bound on `air_door_ticks`
  `ruleset/check/tests.rs`'s. In the client, `command_ui/interface/tests/syndicate.rs` (the AA's Q, W, E, X and C,
  the Phantom's F greyed by tier), the ExpandMenu's tests above (its S and F), `object_render/tunnel.rs` (the doors
  drawn where the sim has them) and `object_render/flight.rs` (the rise and the descent drawn).
- **Null Chamber tests** are `crates/sim/tests/null_chamber/`, under the invariants and the held store's
  checks after every tick: `main` (its def's numbers, its turn as long as the transit delay), `building` (refused at
  Tier 1 and without a Hideout, its 200 Space Crystals and 30 s, no turn while it is a site, a turn in the tick
  it is finished), `turns` (a turn from the tick of the entry, and of a training's end; six Guards in at once with one
  chamber, four done at 2 s and all six at 4 s, and ejected at 3 s four out buffed and two not; the first in served
  whatever their ids; two chambers' eight slots; a turn done kept inside, but no buff once no chamber is left),
  `buff` (a Guard's sight of 7 + 2, and a hit of 10 dealing 7, × 0.8 before its armour of 1; every hit up to the
  319th tick after the exit reduced and none after; a restart, and a second exit without a turn; another player's
  chamber gives none; a Phantom out of the air exit door buffed) and `saves` (turns under way saved at six points and
  replayed; `Held::service` saved and hashed only while set). `buffs/tests.rs` checks that `BuffKind` hashes and
  saves as the abilities did, `ruleset/check/tests.rs` the turn's bound. In the client, the ExpandMenu's tests above
  (its D). `turns` has a turn done before the last chamber is lost leaving buffed, and `buff` a
  buffed Guard on AttackMove engaging where an unbuffed one does, its owner seeing 2 GU farther.
- **Sludge tests** are `crates/sim/tests/sludge/`, under the invariants (N1 and F1 among them): `building`
  (the Vault behind a Hideout for 150 in 800 frames, serving once finished; the Shadebringer behind a Vault for 175 in
  640 frames), `numbers` (its speeds and turn, a one-tile gap, its HP and armour, its trails' width, its smoke's 15 s,
  a full tank's 16 s parked and about 14.3 s at top speed, half with both toggles), `toggle` (on with any charge, 12.5
  a second parked, off at empty, refused at none, the orders kept), `trail` (64 su behind it, its head laid every tick,
  each patch 10 s, at its front while it backs up, where it stands parked), `slow` (0.6 in it and 2 s after, a
  Shadebringer over its own trail and braking across another's, hover units and aircraft not, a box in it but its centre
  out not), `vault` (both toggles off into the network; 10 a second; 2 at a time first come first served; with the Null
  Chamber at once; the EjectMenu's order kept) and `saves` (a save and a replay at eight points; the patches and
  the tanks in the hash and the file only while there are any); with `patches/tests.rs` (the store and its lookups, each
  toggle its own tank). In the client, `command_ui/interface/tests/shadebringer.rs` (R, F, the off key and "Tank
  empty"), `patches_view/tests.rs` (the discs, the fog, the shrink), `crates/game/tests/commands/sludge.rs` (R on and
  off in a game, the trail drawn, the tank bar, the slow's mark) and the Vehicle Assembly's and the ExpandMenu's tests
  (W, and R).
- **Prism tests** are `crates/sim/tests/prism/`, under the invariants (I3 and I5/I7 with their allowance for a
  burst): `thrust` (3 GU toward a point 10 GU away and toward one 1 GU away, the drift during and after it the
  Prism's own, three charges then `NoCharges`, `LacksAbility` for a unit without thrusts, three Shift-queued thrusts
  in a row and a fourth that ends without moving), `launch` (a thrust given while the Prism rises and unfolds
  held, the last one winning, and run once it has unfolded), `one_way` (`OneWay` for the Prism alone, its right-click a Move, a group Enter it ignores, no Null Chamber turn nor buff) and `saves` (a save mid-burst; the thrusts in the hash
  and the file only while a unit has them); with `thrust/tests.rs` (the burst, the waits, the allowance, the hash),
  and the ruleset's (`thrusts_are_structure_and_their_numbers_live`, `a_thrust_keeps_its_numbers_positive`, `one_way_is_data_and_structure`), and `a_one_way_unit_is_let_out_and_not_in` in `sim/network/tests.rs`.
- **Laser Battery tests** are `crates/sim/tests/laser_battery/`, as the real unit: `surges` (18.6 a
  surge from full, the charge falling 5 a second, empty after about 20 s with 11.7 a surge then, Amplify before the
  first surge 86 and emptying the battery, and between two surges spending what it holds), `domains` (mobile ground
  only, deployed air only: `Reject::CannotHit`), `deploy` (3 s each way with the battery charging through them,
  an Attack on an aircraft held while it deploys and one on the ground dropped, a Shift-Move behind a queued Undeploy
  and a Shift-Attack behind a queued Deploy judged by the type it will be), `amplify` (it keeps the orders and fires
  nothing, `LacksAbility` for a Guard), `numbers` (the one-tile gap, armour, HP, speed and braking, Reverse, and
  its Ranges at the ground and the air) and `training` (the Vehicle Assembly's E behind an Optics Lab, 200 in 25 s);
  the golden `syndicate_lasers`; in the client `command_ui/interface/tests/laser_battery.rs` (R and F on both panels),
  `combat_effects/beams.rs` (the beam holds between surges) and the info panel's `"Battery a / b"` line.
- **Transport tests** are `crates/sim/tests/transport/`, under the invariants (U1 among them):
  `production` (the Vehicle Assembly's R behind a Forge, 200 in 25 s, into the network; ejected, boarded),
  `boarding` (four Guards board and a fifth idles beside it; boarding a Transport that drives away; no enemy, no
  vehicle, none while burrowed), `unloading` (four out on the first ring's corners with no overlap, idle; at rest first;
  Shift-queued after a move; refused empty and to a non-carrier; in a packed pocket two out and two aboard until a
  move and another F), `combat` (no shots from a loaded Transport; a
  Peacekeeper may attack it, a Twister may not; it collides with ground units, crushes enemy Recruits, own infantry
  stop it), `death` (three aboard die with it, after it, where it was, their Tunnel Space free; stranded in the network,
  removed with it), `network` (into a Tier 2 Tunnel loaded and out loaded, the EjectMenu listing it alone; a minute
  inside heals and buffs it, not its passengers) and `saves` (a save and a replay with passengers aboard); with
  `carry/tests.rs` (the rings at every facing), `sim/holding/carriers/tests.rs` (a pocket of cliffs: two out, two
  aboard), `ruleset/tests.rs` (`carries` and `domain` are structure) and `tests/default_order.rs` (the right-click
  boards it). In the client, `command_ui/interface/tests/transport.rs` (the panel, F greyed empty),
  `tests/syndicate.rs` (the Vehicle Assembly's R behind a Forge) and `crates/game/tests/combat/main.rs` (the pips, to
  the owner).
- **Landing tests** are `crates/sim/tests/landing/`, under the invariants: `slots` (four out of ammo
  on the four slots, a landing in 1 s holding still, F and the right-click home from anywhere, one down left on
  its slot under an overflight, a right-click on another own Airfield landing it there), `rearm` (2 of 5 in 192 ticks,
  then landed until a Move; an order 5 s in leaves with 2; an Attack Move Shift-queued behind F lifts it off as it
  lands; F alone, full within 10 s and landed; 544 ticks at 30/51 Power), `domains` (an air target landing and
  taking off, a ground one down), `destroyed` (the aircraft on a destroyed Airfield die with it, one taking off
  escapes, one flying home flies on unassigned) and `burst` (the design's: where a moving target stood,
  about 33 on a tank before armour, a clump of infantry own units included, nothing in the air). The unit tests in
  `landing/tests.rs` cover the layout, the claims, the
  rise and the rearm's speed; L1's negative test is in `testing/invariants/landings.rs`.
- **Dragonfly tests** are `crates/sim/tests/dragonfly/`, under the invariants: `training` (the
  Deployment Center's Propulsion Labs behind an Airfield, the Airfield's W refused until it is placed; 175 Space
  Crystals and 4 Supplies, refused with 3 or 174; 20 s, landed on a free slot and still, or rising straight up
  for its rally point from IdleSpeed), `missile` (one missile along its heading downs a Sparrow, then home by itself,
  IdleSpeed over its slot, 16 to land, 64 to rearm, a Move lifting it straight up; air alone, nothing once spent;
  Hornets and Dragonflies silent on a Move, engaging on an Attack Move; a circling Sparrow hit within two passes),
  `approach` (from 20 starts and headings, never stopped in the air; three at once; no slot free: on to the centre),
  `landing` (`tests/landing`'s domains, destroyed and rearm cases for a Dragonfly) and `separation` (two end 48 su
  apart); with `movement/approach.rs`'s unit tests (the straight-in approach; three starts, far, beside and nearly on
  the spot, each at 24 headings) and G1's held case in `testing/invariants/gliders.rs`.
- **Supply Tower tests** are `crates/sim/tests/supply_tower/`, under the invariants, auto-targeting
  off: `placement` (the Tower behind a Radar Station, its free chopper down on it and attached, the choppers it trains
  over its centre), `runs` (a pick-up takes all a station holds as it touches down, a drop-off pays it in, the
  right-click gives each, the gate's refusals), `schedule` (a scheduled chopper down on its station in the delivery's
  first tick after a hover of at most 48 ticks, the bank up by the delivery; one leaving as soon as it is home when the
  deliveries are too frequent; two Towers on one station taking turns, the closer first), `attachment` (eviction, a
  command breaking the attachment, the domains landing and down, the free repair in 159 ticks and 271 at 50/85 Power),
  `sharing` (an Agent's claim kept from a chopper's pick-up) and `supplies` (Verification: 1
  Supply to start, a Field Engineer once a Career Campus stands; a run's Supplies train a Drone Operator). L1's
  chopper arm's negative test is in `testing/invariants/landings.rs`.
- **Airfield tests** are `crates/sim/tests/airfield/`, under the invariants: `training` (the
  Hornet's 150 Space Crystals and 2 Supplies, refused with 1, refunded on a cancel; a new Hornet over its Airfield,
  assigned, hovering, or facing its rally point and flying there), `assignment` (the limit of 4 with the queue; a
  Rebase onto another Airfield with room, refused onto a full one, a group's partly; only aircraft, only onto an own
  Airfield; a destroyed Airfield's aircraft unassigned, their return ended, reassigned only by a right-click),
  `ammo` (5 missiles of 30, then the automatic return home; Attack and Attack Ground refused; a Move interrupting the
  return, the ammo staying at 0; hit on a target standing still and miss on one that moved; the aim turning
  in place), `braking` (a Hornet's drift to rest by drag alone beside a Drone's braking; the map edge); with
  `movement/drag/tests.rs` (the drift and the approach plan), `aircraft/tests.rs` and, in the client,
  `command_ui/interface/tests/airfield.rs`, `command_ui/resolution/tests/airfield.rs` and `tests/combat/` (the ammo
  pips).
- **Upgrade tests** are `crates/sim/tests/upgrades/`, under O1 after every tick: `costs` (2 then 4, 3 then 6, a Tier 3
  Tunnel in the Tier 2 price, two started together, the design's refunds in either order, and the books over random
  starts and cancels), `blocked` (an own neighbour, an enemy's site and Tunnel by the truth, Mountain and Water, every
  map edge at 3 and 4 tiles, the gate's order, and an own lingering ghost that doesn't block and fails on arrival),
  `during` (the reserved area against the owner's ghost and an enemy's, the design's vehicle, the X, the Tunnel
  destroyed) and `completion` (30 s, the HP, Tunnel Space, a reclaim, saves and the replay); the design's 500/600
  is `sim/upgrades.rs`'s unit test. In the client, `command_ui/interface/tests/syndicate.rs` (Q and its reasons),
  `hud/info_panel/hint.rs`'s (the price), `hud/info_panel/activity.rs`'s (the line), `placement/tunnel_areas/tests.rs`
  (the reserved area among the own areas the rings count), `crates/game/tests/commands/tunnel_upgrade.rs` (Q, the
  progress, X's refund, the larger area, what blocks it) and `crates/game/tests/commands/agent_ui/ghost.rs` (the ghost
  red over the reserved area, the rings red over it, the current area while selected).
- **Game end tests** are `crates/sim/tests/game_end/` (defeat by a removal and in combat, plates counting; no
  defeat without a structure ever owned; the units made neutral and idle; every command of a defeated player
  refused; a 1v1, three players defeated one after the other, and the draws of the design: two players defeated in one
  tick, and the last two of three; no producer handed over; a save across a defeat and the end, and old saves; in
  modules by topic: `defeat`, `on_defeat`, `end_of_game`, `saves`) and,
  in the client, `crates/game/tests/game_end/` (`outcome`: the banners, Draw for everyone, the stop; `recording`:
  the saved recording, QA's end; `results`: the results screen of the design in a three-player game, under the debug
  player switch and in a replay, the draw seen from it, the spectator's fog; `notice`: the defeat notice of the design,
  every other player told, under the debug player switch) with the unit tests of `hud/results.rs`
  (who leaves, allies included, which the sim can't make yet). The fuzz games of `robustness.rs` give each player a
  base the stream never removes, so that a debug removal doesn't end them; a fight still can (a Grenadier, or a Laser
  Turret in its owner's Tunnel Area, takes a base), and then the tick after the end checks that every command is refused
  and changes nothing, and the stream goes on in a new game (any seed does, none is hunted for). One seed
  is one sample, which the next kind or rule reshuffles: **the ignored `robustness::seed_sweep`** plays
  the first 256 seeds' streams and lists every one that panics, with its message (each of the fuzz's own checks names
  what broke and the tick). A slice that changes the sim runs it before it reports: `cargo test -p sc_sim --release
  --test sim_game robustness::seed_sweep -- --ignored --nocapture`, about 4 s. At present all 256 pass, and 9 of them end a
  game, which the fixed seed no longer does.
- **Determinism tests** compare `Sim::state_hash()`, an FNV-1a 64 hash of the whole state except the events. Run the
  same scenario and inputs twice, or play back a `Replay`, and compare the hashes (`determinism.rs`, with the replay
  checkpoints). Every state type's hash impl destructures it (`hash.rs`), so a new field doesn't compile until it is
  hashed, and `sim/tests/hash.rs` changes each field in turn and checks the hash changes. The golden games (`golden/`) pin the hashes from build to build: see Replays and golden hashes.

# Space Crystals — Design Documents

Index of the design docs. Paths are relative to this folder.

**Numbers are placeholders** (user, 2026-12-15): **every number in these docs is a placeholder until the numbers pass, unless it is marked settled** ("**settled**", with who settled it and when). This includes numbers the user gave, which were mostly given "for now", and every size, speed, timing and cost. In particular:
- **Sizes** (Silhouettes, footprints), **movement timings** (StrideCycle, StridePattern, TurnRate, speeds) and **ability durations** may all change after testing.
- **Art Director**: don't build anything that depends on an exact number, such as walk animations timed to a unit's stride, until that number is marked settled. Ask (an `ANNNN` question) if you need a number pinned sooner.
- **What "settled" means** (user, 2026-12-16): a settled number is a **real value, to be playtested for what it is** (for balance), not a stand-in used only to check that the mechanics work, as earlier numbers were. Playtesting may still lead the user to change it; nobody else retunes it.
- Notes such as "placeholder" or "designer reading" next to a number remain, but the absence of such a note does **not** mean a number is settled.

**References:** cross-file references are written as `path/to/file.md > Section > Subsection`. A reference without a file path (e.g. "see Recruit > Gathering") points into the same faction's folder: it starts with a unit or structure name, meaning that object's file (`units/recruit.md > Gathering`), or with a section of a faction file or folder README (or the same `systems/` / `core/` area).

## core/ — game-wide foundations
| File | Contents |
|---|---|
| `core/scale.md` | Units of measure: SimulationFrame (16/s), GridUnit, SpaceUnit (64 per grid unit) |
| `core/lore.md` | Space Crystals lore, faction lore |
| `core/camera.md` | Zoom, panning, starting position, HUD layout |
| `core/art_direction.md` | 2.5D pixel art: square grid + 3/4 view, sprites pre-rendered from 3D models, 64 px per tile, building orientations, unit facings (16/32), elevation display |
| `core/arena.md` | Arena: test mode for fights; place two armies and defences by hand on an open arena (no map), set research per side, running cost totals, play one side against a combat AI (attack-move / hold position), restart, edit, save and load setups |
| `core/game_flow.md` | Game flow and menus: main menu (Custom Game, Arena, Map Editor, Load Replay, Exit), Custom Game setup (2 players, factions incl. Random, computer profile, map list, random start positions), replays (always saved, viewer: vision modes, speeds, progress bar); everything returns to the main menu |
| `core/game_rules.md` | Defeat Condition (shared across factions); computer players (playtest tool) |
| `core/entities.md` | Entity hierarchy: Faction, Player, Object Type, Structure Type, Placement Validation (incl. Worker-Built Structures), instances; UpgradesPerLevel stat |
| `core/map.md` | Tiles, tile presets (Buildable/Traversible/Rugged/Drillable/Recruitable), Elevation (corner heights, slopes, flat-only building), Space Crystals patches, Supply Delivery Stations |
| `core/map_editor.md` | Map editor: map creation settings, map types (Skirmish Default / Custom), per-object resource values, per-faction Starting Layouts (overlay, Skirmish Default restriction, outdated flags), Symmetry (chosen at creation, generated), custom tile presets |
| `core/vision.md` | Vision, visibility states, elevation |
| `core/tech_and_research.md` | Shared Tech Prerequisite rules, Tech Gates, and Research rules (with faction exceptions) |

## systems/ — shared gameplay systems
| File | Contents |
|---|---|
| `systems/units.md` | Unit attributes, collision (incl. crushing), movement models, unit bases (infantry, vehicles, air), turrets |
| `systems/combat.md` | Attack phases, targeting, attack types, damage calculation (armor, directional, AoE, minimum), shields |
| `systems/controls/selection.md` | ControlState, selection and SelectionGroups (incl. no smart-casting), box and click selection, control groups, group cycling |
| `systems/controls/interface.md` | Key rebinding, interface states and transitions, command panel (grid, standard slots, rally points), DefaultState, right-click resolution, AwaitingTarget, cursor target, BasicCombatUnitInterfaceState |
| `systems/controls/hud.md` | HUD bar, Minimap, SelectionPanel, pointer display types (cursor), command indicators |
| `systems/controls/commands.md` | Unit commands (+ group destinations / magic box): Move, Attack, Attack Ground, Attack Move, Patrol, Hold, Stop, Reverse, Enter |
| `systems/controls/behaviors.md` | Core principle (predictable, not optimal), behavior states, turret scanning, auto-targeting, path knowledge |
| `systems/controls/command_behaviors.md` | One behavior per command: moving, attacking, reversing, attack-move, patrol, hold, stop |
| `systems/controls/action_channels.md` | Action channels: locomotion, orientation, attack phases (base and turret) |

## systems/mechanics/ — shared mechanics, one per file
(user, 2026-11-28; Q0193) Each mechanic is defined once, independently of the units, often as a few **archetypes**; unit and structure docs say which mechanic and archetype they use, with their own parameters and exceptions. A new mechanic gets its doc before the first unit that uses it.

| File | Contents |
|---|---|
| `systems/mechanics/modes.md` | Unit modes: Deploy (an order; type changes on completion) and Toggle (a mode switch; type changes at the press) |
| `systems/mechanics/aircraft_landing.md` | Aircraft landing (Vertical, Runway, Field landing; landed-aircraft rules) and rearming (Assigned base, Network base) |
| `systems/mechanics/garrisoning.md` | Garrisoning: occupants fire out (Garrison structure; Garrison vehicle to be defined) |
| `systems/mechanics/hp_restoration.md` | Restoring HP: Repair (by workers), Healing area, Regeneration |
| `systems/mechanics/energy_and_effects.md` | Energy pools; casts (Instant, Targeted area, Targeted unit, Channel, Drain toggle); timed effects (buffs, debuffs); ground fields |
| `systems/mechanics/production.md` | Unit production: common queue rules (paid when queued, capacity reserved at start, blocked exit, destroyed refunds); Queue producer, Pool producer |
| `systems/mechanics/construction.md` | Construction: payment and refunds; Builders outside, Builder inside, Placed by a constructor |
| `systems/mechanics/spawned_objects.md` | Stocks and purchase; spawned objects: Piloted object, Deployed object, Copy |
| `systems/mechanics/gathering.md` | Gathering: Worker round trip (job rules), Stationary extractor |
| `systems/mechanics/multi_hit_attacks.md` | Multi-hit attacks: several deliveries per attack cycle (HitCount, HitInterval), ammo per cycle, upgrades per hit |
| `systems/mechanics/damage_by_distance.md` | Damage by distance: MaxDamage point-blank to MinDamage at base Range (unused since 2026-12-18) |
| `systems/mechanics/multiple_weapons.md` | Multiple weapons on one unit: weapons split targets by domain, one target at a time, separate reloads |
| `systems/mechanics/damage_ramp.md` | Damage ramp: an attack's damage grows with the time held on one target, up to a cap; resets instantly on leaving it |
| `systems/mechanics/stealth_and_detection.md` | Stealth and detection: hidden objects (invisible units and underground objects alike), detectors and DetectionRadius |
| `systems/mechanics/carrying.md` | Carrying units: Ground, Landing, Docked and Hangar carriers, Paradrop; loading, unloading, passengers, carrier destroyed |
| `systems/mechanics/stasis.md` | Stasis: a unit frozen in time; can't act, nothing can affect it (Stasis Shield, Preservation) |
| `systems/mechanics/ability_cooldowns.md` | Ability cooldowns: abilities limited by their own timers, no energy |
| `systems/mechanics/disabled.md` | Disabled (vehicle state): a ground vehicle fully shut down for a time (held, can't be pushed, processes pause, auras stop, orders held); any source |
| `systems/mechanics/disable.md` | Disable (tether): a targeted cast that disables one vehicle for a time, broken by a leash |
| `systems/mechanics/refract.md` | Refract: instant self-cast on a cooldown, invisible for a short time; firing or using another ability ends it |
| `systems/mechanics/shield_regeneration_aura.md` | Shield regeneration aura: passive, free, flat shield regen bonus to nearby own objects (per-source who/bonus/radius); no stacking; off while the source is disabled or in stasis |
| `systems/mechanics/blight.md` | Blight: toxin left on the ground in patches, picked up by objects' whole shape (ground cleaned), adding to one blight timer; constant damage over time to HP, ignoring armour and Shields |
| `systems/mechanics/suicide_charge.md` | Suicide charge: targeted on an object, the unit charges it and detonates on contact, area hit centred on the contact point (friendly fire) |
| `systems/mechanics/anchored_teleport.md` | Anchored teleport: a two-stage blink (launch a projectile, teleport to it in flight) |

## factions/ — one folder per faction
| File | Contents |
|---|---|
| `factions/gdo/overview.md` | GDO identity and resources (Space Crystals, Supplies, Power, Unit Control) |
| `factions/gdo/economy.md` | Starting Conditions, Opening Economy Baseline, Economy Targets (GDO vs Colonists), Generator, Extraction Facility, Extraction Plate, Supply Tower |
| `factions/gdo/structures/README.md` | GDO Build Area; index of GDO structures |
| `factions/gdo/structures/deployment_center.md` | Primary construction structure; build queue, cancellation |
| `factions/gdo/structures/barracks.md` | Infantry production |
| `factions/gdo/structures/arsenal.md` | Combat research: Missile Weapons, Barrel Weapons, Field Armor (3 levels each) |
| `factions/gdo/structures/career_campus.md` | Advanced personnel; one-off research (Shield Training, Mechanical Expertise, Improved Communications) |
| `factions/gdo/structures/factory.md` | Vehicle production |
| `factions/gdo/structures/radar_station.md` | Reconnaissance |
| `factions/gdo/structures/advanced_mechanics.md` | Vehicle upgrades; Vehicle Plating, Reinforced Structures (3 levels each); Reinforced Barrels, Advanced Minelaying (one-offs) |
| `factions/gdo/structures/airfield.md` | Aircraft production; Aircraft Support |
| `factions/gdo/structures/industrial_powerplant.md` | Power generation |
| `factions/gdo/structures/propulsion_labs.md` | Advanced aircraft; Reinforced Airframes (3 levels); Automated Rearming, Expanded Cargo Bay (one-offs) |
| `factions/gdo/structures/defense_system.md` | Constructs defenses |
| `factions/gdo/structures/missile_turret.md` | Defensive turret |
| `factions/gdo/structures/bunker.md` | Field Engineer-built garrison |
| `factions/gdo/structures/first_aid_tent.md` | Field Engineer-built healing |
| `factions/gdo/structures/outpost.md` | Prospector-deployed build radius |
| `factions/gdo/units/README.md` | Index of GDO units |
| `factions/gdo/units/peacekeeper.md` | Basic infantry; Riot Shield |
| `factions/gdo/units/rocketman.md` | Missile infantry (Arsenal); Target Lock, MinRange |
| `factions/gdo/units/drone_operator.md` | Suicide-drone infantry (Career Campus) |
| `factions/gdo/units/field_engineer.md` | Repairs buildings/vehicles; builds Bunker, First Aid Tent |
| `factions/gdo/units/raptor.md` | Fast wheeled homing-missile vehicle (Factory) |
| `factions/gdo/units/twister.md` | Wheeled AA vehicle with mines (Factory) |
| `factions/gdo/units/artillery_rig.md` | Deployable artillery (Factory, Advanced Mechanics); deploy model |
| `factions/gdo/units/prospector.md` | Expansion vehicle; deploys into an Outpost |
| `factions/gdo/units/hornet.md` | Air-to-ground hover chopper (Airfield) |
| `factions/gdo/units/dragonfly.md` | Air-to-air glider fighter (Airfield, Propulsion Labs) |
| `factions/gdo/units/skyhauler.md` | Supply and unit transport aircraft (was the Supply Chopper) |
| `factions/syndicate/overview.md` | Syndicate identity and resources (Space Crystals, Supplies, Tunnel Space); research rules (level lines need Tunnel tiers) |
| `factions/syndicate/tunnels.md` | Tunnel Network (incl. losing Tunnels, neutral expansions), Tunnel (stats, sides, tiers), construction and upgrade rules, cost scaling |
| `factions/syndicate/tunnel_menus.md` | Tunnel panel: DefaultState, Eject and Expand menus, expansion placement, expansions under construction |
| `factions/syndicate/tunnel_area_and_space.md` | Tunnel Area (display, non-overlap rule), Tunnel Space (incl. production) |
| `factions/syndicate/structures/README.md` | Tech tree overview, Tunnel Expansion rules (requirements, rally points), Surface Defensive Structures; index |
| `factions/syndicate/structures/hideout.md` | Infantry production expansion |
| `factions/syndicate/structures/optics_lab.md` | Laser tech building; researches Laser Weapons (3 levels), Refract, High-Density Batteries, Precision Collimators |
| `factions/syndicate/structures/chemical_plant.md` | Explosives/propulsion tech building; researches Explosive Weapons (3 levels), Pressurized Tanks, Concussive Charges |
| `factions/syndicate/structures/vault.md` | Re-arming/recharging, network-wide |
| `factions/syndicate/structures/vehicle_assembly.md` | Ground vehicle production (Tier 2) |
| `factions/syndicate/structures/forge.md` | Advanced materials (Tier 2); researches the armour lines Combat Suits, Armored Chassis, Hardened Fuselages |
| `factions/syndicate/structures/null_chamber.md` | Insight, the exit buff for manned units; researches Premonition (damage reduction) and Urgency (infantry speed) |
| `factions/syndicate/structures/aerospace_assembly.md` | Aircraft and satellite production (Tier 3) |
| `factions/syndicate/structures/orbital_command.md` | Orbital coordination; Prism prerequisite (Tier 3); researches Prism upgrades (Reserve Boosters, Wide-Field Optics) |
| `factions/syndicate/structures/laser_turret.md` | Pop-up defensive turret, built by Tunnels; goes neutral with its Tunnel |
| `factions/syndicate/units/README.md` | Shared rules (red lasers); index of Syndicate units |
| `factions/syndicate/units/agent.md` | Worker: pistol, crystal/Supplies gathering, building (Tunnel Construction Flow) |
| `factions/syndicate/units/guard.md` | Basic laser infantry, ground+air (Optics Lab); Sonic Grenade (infantry slow, Vault rearm) |
| `factions/syndicate/units/grenadier.md` | Grenade AoE infantry (Chemical Plant); EMP Grenade (disables vehicles, Vault rearm) |
| `factions/syndicate/units/assault_bike.md` | Fastest wheeled vehicle, mortar turret; Refract |
| `factions/syndicate/units/shadebringer.md` | Support vehicle: Sludge and Cover (smoke) toggles (Vault); Refract |
| `factions/syndicate/units/laser_battery.md` | Battery-powered laser tank; Amplify, Deploy (AA), Relay through Prisms |
| `factions/syndicate/units/subterranean_transport.md` | Infantry transport that burrows (DrillUnit, Forge) |
| `factions/syndicate/units/phantom.md` | Hovering laser aircraft, ground+air (Optics Lab) |
| `factions/syndicate/units/specter.md` | Single-payload glider bomber; re-arms in Tier 3 Tunnels (Vault + Chemical Plant) |
| `factions/syndicate/units/prism.md` | Satellite: laser relay, one-way launch, thrust charges (Orbital Command) |
| `factions/cults/overview.md` | Cults identity and resources (Space Crystals, Unit Control) |
| `factions/cults/economy.md` | Starting Conditions, building mechanics (Recruit-time principles, group construction, evacuation), economy check |
| `factions/cults/structures/README.md` | Tech tree overview; index of Cults structures |
| `factions/cults/structures/recruitment_hall.md` | Starting structure: Recruit production, Recruitment Area and tile claiming, Unit Control |
| `factions/cults/structures/storage.md` | Space Crystals drop-off |
| `factions/cults/structures/armory.md` | Trains Recruits into combat units |
| `factions/cults/structures/gunworks.md` | Tech/Weaponry T2 support; researches Gun Tuning (3-level weapon line), Long Barrels |
| `factions/cults/structures/garrison.md` | Defensive structure |
| `factions/cults/structures/junkyard.md` | Tech/Weaponry T2 vehicle production |
| `factions/cults/structures/grease_pit.md` | Tech/Weaponry T2 support; researches Welded Armor and Aircraft Plating (armour lines), Blight Payload, Last Resort |
| `factions/cults/structures/airstrip.md` | Tech/Weaponry T3 aircraft production |
| `factions/cults/structures/scrap_hangar.md` | Tech/Weaponry T3 support; researches Second Chance (Pilgrim passengers bail out), Reliable Frames (Sparrow/Pilgrim HP) |
| `factions/cults/structures/temple.md` | Mystical T2; research (augmentation lines, Fervor, Empowerment), Recruit staffing |
| `factions/cults/structures/cathedral.md` | Mystical T3; trains Disciples |
| `factions/cults/structures/shrine.md` | Mystical T3; rituals, energy, abilities |
| `factions/cults/augmentation.md` | Augmentation system, Altar |
| `factions/cults/units/README.md` | Index of Cults units |
| `factions/cults/units/recruit.md` | Worker: gathering, building, Armory entry |
| `factions/cults/units/militant.md` | Basic combat infantry |
| `factions/cults/units/gunner.md` | Heavier-hitting infantry |
| `factions/cults/units/disciple.md` | Spell caster: Shroud, Mirage (Cathedral) |
| `factions/cults/units/seeker.md` | Light wheeled vehicle, 360° machine-gun turret, ground+air (Junkyard, 2 Recruits) |
| `factions/cults/units/hand_of_heaven.md` | Long-range shoot-and-scoot missile vehicle, tracked, area damage (Junkyard, 3 Recruits); Smite / Blight Payload toggle |
| `factions/cults/units/prayer_mobile.md` | Wheeled caster vehicle with a megaphone, Inspire and Suppress (Junkyard, 2 Recruits, Temple) |
| `factions/cults/units/bastion.md` | Heavy front-line tracked vehicle, Garrison on treads: 4 infantry fire out, even on the move (Junkyard, 4 Recruits, Grease Pit) |
| `factions/cults/units/sparrow.md` | Small glider, 45° MG turret, air+ground, never lands (Airstrip, 1 Recruit) |
| `factions/cults/units/pilgrim.md` | Paratrooper glider: loads 16 infantry landed on an Airstrip, parachute drop (Airstrip, 2 Recruits, Scrap Hangar) |
| `factions/colonists/overview.md` | Colonists identity and resources (Space Crystals, Alloys, Essence, Flux, Beacon Capacity) |
| `factions/colonists/economy.md` | Beacon Deployment, Beacon, Warp In, Starting Conditions, Egress Node, refining (Alloy Furnace, Essence Refinery, Flux Reactor) |
| `factions/colonists/structures/README.md` | Tech Model, Portals (upgrade line, exits); index of Colonists structures |
| `factions/colonists/structures/robo_portal.md` | Drone production (standalone) |
| `factions/colonists/structures/bio_portal.md` | Basic military production |
| `factions/colonists/structures/heavy_portal.md` | Portal upgrade stage 2; produces vehicles (Lancer, Shield Battery, Warden, Demolisher) |
| `factions/colonists/structures/star_portal.md` | Portal upgrade stage 3; produces aircraft (Talon) |
| `factions/colonists/structures/exophysics_engine.md` | Tech building; unlocks Skysling; antimatter weapons research, Field Catalysts |
| `factions/colonists/structures/skysling.md` | Anti-air defense: 5-missile homing salvo, air only (requires Exophysics Engine) |
| `factions/colonists/structures/fusion_core.md` | Tech building; unlocks Plasma Turret; shield and energy weapon research, Plasma Drills, Power Cells, Stasis Shield |
| `factions/colonists/structures/plasma_turret.md` | Anti-ground defense: instant plasma streak, single target (requires Fusion Core) |
| `factions/colonists/structures/relay_array.md` | Communications tech building; Low-Latency Control (machine speed), Wideband Sensors (Observer sight) |
| `factions/colonists/structures/navigation_spire.md` | Large-aircraft navigation tech building; Charge Accelerators, Hangar Fabricators (Carrier) |
| `factions/colonists/structures/psionic_amplifier.md` | Psionic tech building; Psionic Resonance, Preservation (Psion) |
| `factions/colonists/structures/structural_analyzer.md` | Materials-analysis tech building; armour research, Compact Storage |
| `factions/colonists/units/README.md` | Index of Colonists units |
| `factions/colonists/units/drone.md` | Worker: jobs, gathering, patch occupancy, deploying into Beacons |
| `factions/colonists/units/shield_battery.md` | Shield Battery: Heavy Portal treaded support vehicle (Fusion Core + Structural Analyzer): Overcharge, Stasis Shield (own or enemy); passive Regeneration Field (+2 shields/s, own ground units and buildings) |
| `factions/colonists/units/transporter.md` | Transporter: Robo Portal hover aircraft, Colonists transport: teleports one own unit from anywhere to itself (energy) |
| `factions/colonists/units/carrier.md` | Carrier: Star Portal large aircraft (Navigation Spire); unarmed hovering Talon support: 6 Talons aboard (Enter / portal rally into it), repair + charging (Overcharge on exit), Launch Talons, air shield aura |
| `factions/colonists/units/psion.md` | Psion: Bio Portal psionic heavy infantry; anti-vehicle disruptor (Disable tether, Phase Anchor / Phase Shift blink, Preservation self-stasis); energy (Disable, Preservation) and a cooldown (Phase Anchor); strong melee |
| `factions/colonists/units/demolisher.md` | Demolisher: Heavy Portal treaded semi-siege vehicle (Structural Analyzer): damage-ramp energy beam, outranges every static ground defense |
| `factions/colonists/units/warden.md` | Warden: Heavy Portal hover vehicle with two weapons (missile salvo vs air, AoE torpedo vs ground; Exophysics Engine) |
| `factions/colonists/units/talon.md` | Talon: Star Portal all-round combat glider (plasma bolts, air and ground, ±30° turret, wide turns) |
| `factions/colonists/units/observer.md` | Observer: flying invisible detector machine (Robo Portal; was "Scout", then "Wisp") |
| `factions/colonists/units/lancer.md` | Heavy Portal fast hover vehicle: narrow-arc beam, damage by distance (more up close), ground only |
| `factions/colonists/units/slinger_missile.md` | Slinger (Missile): Bio Portal heavy infantry, 3-missile homing salvo (multi-hit), air only; shared Slinger profile |
| `factions/colonists/units/slinger_rifle.md` | Slinger (Rifle): the Slinger's ground form (Legionnaire (Rifle)'s plasma rifle) |
| `factions/colonists/units/legionnaire_sabre.md` | Melee form of the Legionnaire |
| `factions/colonists/units/legionnaire_rifle.md` | Ranged form of the Legionnaire |
| `factions/colonists/units/weapon_conversion.md` | Legionnaire (Sabre ↔ Rifle) and Slinger (Missile ↔ Rifle) conversion rules |

## archive/ — not live design
| File | Contents |
|---|---|
| `archive/designer_notes.md` | Early session notes (Feb–Mar 2026). Historical only. |
| `archive/to_be_converted.md` | Old-format content from before the formal entity style. Mostly superseded; not yet verified that every unique detail was carried over. |

**One file per unit and per structure** (2026-11-25): each faction has `units/` and `structures/` folders; each folder's `README.md` holds the rules shared by its objects and an index.

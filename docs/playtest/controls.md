# Controls

Every key of the game and every faction's command panels, for a playtest ([the playtest notes](README.md)). From
*Keys* on, this page is generated from the code: the keys from the bindings table, the panels from the panel
templates, as the game builds them, with the hints' names and why a button is greyed. A test,
`playtest_docs::controls` in `crates/game/tests/playtest_docs/`, fails when the page no longer matches the code, so
after a change to a template or a binding, regenerate it and commit it with the change:

    UPDATE_DOCS=1 cargo test -p space_crystals --test game playtest_docs::controls

How to read the panels:

- **Keys** is the button's key, and for a button in a menu the keys that open the menu first: `Q → W` is W in the
  menu Q opens. Z (or Esc) goes back out of a menu. A menu that is the same as an earlier one says so instead of
  being listed again.
- **Button** is the button's label, **Command** its name as its hint shows it (the hint, at the foot of the
  InfoPanel, names the button under the pointer, with its key and its price).
- **Notes**: `click a target` (the command waits for a click, see *Aiming and placing* below), `place it` (a
  building's ghost follows the cursor), "Shift queues" (with Shift held, the order goes after the unit's others),
  `opens a menu`.
- **Greyed** buttons: pressing one shows why, over the map, in the words the notes quote. `Not available yet` is a
  type or a command not in the game yet; `Not available for this unit` a command of the panel that this type can't
  use. `Requires a Temple` is a prerequisite: the button is greyed, and says so, until the player owns one.
- Each panel is that of one object of the type with everything it counts at hand (Recruits in a pool, a load,
  returning Drones). In a game a button can also be greyed for the moment: too few Space Crystals or Supplies, no
  Recruit of that kind inside, nothing to cancel, the building still being built. Pressing it says why. A unit's
  spell greyed only while it cools down or lacks the energy still queues with Shift: the step waits its turn, and if
  the spell still can't go then, it is dropped with the same message.

Not in the tables: the minimap, where a left-click or a drag centres the camera, a right-click is the selection's
right-click on the ground there, and while a command waits for its target a left-click gives it that ground (see
[the M5 notes](m5.md)); and the selection's portraits: a click keeps only that unit selected, Ctrl+click every unit
of its type in the selection, Shift+click takes it out (Ctrl+Shift+click its type), Alt+click centres the camera on it.

<!-- generated: controls, begin; regenerate it, don't edit it -->

## Keys

### The camera

| Keys | Does |
|---|---|
| Left arrow | Pan west (held) |
| Right arrow | Pan east (held) |
| Up arrow | Pan north (held) |
| Down arrow | Pan south (held) |
| Middle button | Drag the map (held) |
| The cursor at the screen's edge (within 8 pixels) | Pan the camera that way |

### Selecting

| Keys | Does |
|---|---|
| Left click | Select: click a unit or a building, or drag a box; while a command awaits its target, click the target |
| Tab | The next type in the selection, whose panel shows |
| Shift+Tab | The previous type in the selection |
| Shift (held) | With a click or a box: add to the selection, or take a unit out of it; on a portrait, take it out |
| Ctrl (held) | With a click: every unit of that type on screen |
| Alt (held) | With a click on a portrait: centre the camera on that unit |

### Control groups

| Keys | Does |
|---|---|
| Ctrl+0 … Ctrl+9 | Make the selection that control group |
| Shift+0 … Shift+9 | Add the selection to that control group |
| 0 … 9 | Select that control group |
| 0 twice … 9 twice | Select that control group and centre the camera on it |

### Commands

| Keys | Does |
|---|---|
| Right click | The selection's right-click on what is under the cursor, which the pointer previews (below): move, attack, gather, drop off, enter, assist, repair, or a building's rally point; while a command awaits its target or a building is placed, cancel it |
| Esc | Cancel the command that awaits its target; in a menu or while placing, go back one step |
| Shift (held) | With an order: queue it after the unit's orders |

The command panel, at the bottom right, has 12 buttons; a key presses each, or a click. Its keys, as on the keyboard:

| Q | W | E | R |
|---|---|---|---|
| A | S | D | F |
| Z | X | C | V |

Z is Back in every menu, as Esc is, and while a command awaits its target. On every unit, A is Attack (shown while one of the selected units can attack) and X is Stop; on a building, X cancels, and C sets the rally point.

### Placing a building

| Keys | Does |
|---|---|
| R | Turn the building clockwise |
| Shift+R | Turn it the other way |
| F | Flip it left to right |
| Shift+F | Flip it top to bottom |

### The game

| Keys | Does |
|---|---|
| Space | Centre the camera on the latest minimap alert |
| F11, Alt+Enter | Full screen or a window |
| F10 | The playtest menu, which pauses the game: Resume, Restart, Quit |
| F5 | In a play-test from the map editor: back to the editor |

### Debug keys (with debug commands on, as they are unless `--no-debug`)

| Keys | Does |
|---|---|
| G | The tile grid |
| P | The units' paths |
| F2 | Switch to the next player: hot-seat |
| F3 | The fog of war off and on |
| F8 | With `--tuning <dir>`: restart the game with the directory's data, read again |

### Replays (`--replay`)

| Keys | Does |
|---|---|
| K | Pause and resume |
| . | Play one tick |
| - | Slower |
| = | Faster |

### Aiming and placing

- **Aiming** ("click a target" in the panels' notes): the pointer is a crosshair. Left-click the target; with Shift (held) the order is queued and the aim goes on until Shift is let go. Right click, Esc or Z cancels.
- **Placing** ("place it"): the building's ghost follows the cursor, green where it can stand and red where it can't. Left-click places it; the placing keys above turn it; Esc or Z goes back. Right click stops placing (a building the Deployment Center has ready stays ready).
- **The pointer** shows what a right-click would do there, or the awaited click; over an object, a dot in its owner's colour (yours green, an enemy's red, neutral yellow). Its colours are placeholders:

| Pointer | Means |
|---|---|
| Green | Move there, or follow the unit; a building's rally point |
| Red | Attack it; aiming an Attack at the ground, Attack Move there |
| Crimson | Attack Ground there |
| Orange | Patrol there |
| Cyan | Gather from it |
| Gold | Drop off the load there, or make it the drop-off |
| Violet | Enter it |
| Yellow-green | Help build it |
| Tan | Repair it |
| Pink | Cast there, its circle on the ground |
| Pale yellow, two linked rings | Relay to it |
| Red and green stripes | The selected units would do different things |
| Grey | Nothing |

## GDO

### Units

#### Peacekeeper (PK)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Raise | Raise Shield |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Peacekeeper (Shielded) (PS)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Lower | Lower Shield |  |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Field Engineer (FEN)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Constr | Construct | opens a menu |
| W → Q | BKR | Build Bunker | place it; Shift queues |
| W → W | FAT | Set up First Aid Tent | place it; Shift queues |
| D | Repair | Repair | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Rocketman (RN)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Lock | Target Lock | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Raptor (RR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Twister (TR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Lay | Lay Mine | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | ME | Buy Mine |  |
| X | Stop | Stop | Shift queues |

#### Prospector (PR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | OT | Deploy into Outpost | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Artillery Rig (ARG)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Deploy | Deploy | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Artillery Rig (Deployed) (ARD)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Undep. | Undeploy | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Hornet (HT)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| F | Base | Return to Base | Shift queues |
| X | Stop | Stop | Shift queues |

#### Dragonfly (DY)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | Base | Return to Base | Shift queues |
| X | Stop | Stop | Shift queues |

#### Drone Operator (DO)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Launch | Launch Drone | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | DRN | Build Drone |  |
| X | Stop | Stop | Shift queues |

#### Drone (DRN)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Supply Chopper (SCR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | PickUp | Pick Up Supplies | click a target; Shift queues |
| S | Drop | Drop Off Supplies | click a target; Shift queues; greyed: "Not carrying resources" |
| D | Attach | Attach to Tower | click a target; Shift queues |
| F | Unload | Unload All | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

### Buildings

#### Deployment Center (DC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Basic | Basic Construction | opens a menu |
| Q → Q | GN | Build Generator |  |
| Q → W | BR | Build Barracks |  |
| Q → E | EF | Build Extraction Facility |  |
| Q → R | SPT | Build Supply Tower | Requires a Radar Station |
| Q → A | RS | Build Radar Station | Requires a Generator |
| Q → S | AL | Build Arsenal | Requires a Barracks |
| Q → D | CC | Build Career Campus | Requires a Barracks |
| Q → F | DS | Build Defense System | Requires a Radar Station; Requires an Arsenal |
| W | Adv. | Advanced Construction | opens a menu |
| W → Q | FY | Build Factory | Requires a Barracks |
| W → W | AM | Build Advanced Mechanics | Requires a Factory |
| W → E | AD | Build Airfield | Requires an Advanced Mechanics |
| W → R | PL | Build Propulsion Labs | Requires an Airfield |
| W → A | IP | Build Industrial Powerplant | Requires an Advanced Mechanics |

**While it builds:** E Place the building (greyed: "Still under construction"), X Cancel Construction.

**Once the building is ready:** E Place the building, X Cancel Ready Building.

#### Barracks (BR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | PK | Train Peacekeeper |  |
| W | RN | Train Rocketman | Requires an Arsenal |
| E | FEN | Train Field Engineer | Requires a Career Campus |
| R | DO | Train Drone Operator | Requires a Career Campus |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

#### Extraction Facility (EF)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | EP | Build Extraction Plate |  |

**While it builds:** Q Place the building (greyed: "Still under construction"), X Cancel Construction.

**Once the building is ready:** Q Place the building, X Cancel Ready Plate.

#### Career Campus (CC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | ST | Research Shield Training |  |
| W | ME | Research Mechanical Expertise |  |
| E | IC | Research Improved Communications |  |
| X | Cancel | Cancel Upgrade |  |

#### Arsenal (AL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | MW L1 | Research Missile Weapons Level 1 | then Missile Weapons Level 2, Requires a Supply Tower; then Missile Weapons Level 3, Requires a Propulsion Labs |
| W | BW L1 | Research Barrel Weapons Level 1 | then Barrel Weapons Level 2, Requires a Supply Tower; then Barrel Weapons Level 3, Requires an Advanced Mechanics |
| E | FA L1 | Research Field Armor Level 1 | then Field Armor Level 2, Requires a Supply Tower; then Field Armor Level 3, Requires a Career Campus |
| X | Cancel | Cancel Upgrade |  |

#### Factory (FY)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | RR | Train Raptor |  |
| W | TR | Train Twister |  |
| E | PR | Train Prospector | Requires an Advanced Mechanics |
| R | ARG | Train Artillery Rig | Requires an Advanced Mechanics |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

#### Airfield (AD)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | HT | Train Hornet |  |
| W | DY | Train Dragonfly | Requires a Propulsion Labs |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

#### Advanced Mechanics (AM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | VP L1 | Research Vehicle Plating Level 1 | then Vehicle Plating Level 2, Requires a Supply Tower; then Vehicle Plating Level 3, Requires an Industrial Powerplant |
| W | RS L1 | Research Reinforced Structures Level 1 | then Reinforced Structures Level 2, Requires a Supply Tower; then Reinforced Structures Level 3, Requires an Industrial Powerplant |
| E | RB | Research Reinforced Barrels |  |
| R | AM | Research Advanced Minelaying |  |
| X | Cancel | Cancel Upgrade |  |

#### Propulsion Labs (PL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | RA L1 | Research Reinforced Airframes Level 1 | then Reinforced Airframes Level 2, Requires a Supply Tower; then Reinforced Airframes Level 3, Requires an Industrial Powerplant |
| W | AR | Research Automated Rearming |  |
| E | ECB | Research Expanded Cargo Bay |  |
| X | Cancel | Cancel Upgrade |  |

#### Radar Station (RS)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Scan | Scan | click a target |

#### Defense System (DS)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | MTT | Build Missile Turret |  |

**While it builds:** Q Place the building (greyed: "Still under construction"), X Cancel Construction.

**Once the building is ready:** Q Place the building, X Cancel Ready Turret.

#### Bunker (BKR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| A | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Supply Tower (SPT)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | SCR | Train Supply Chopper |  |
| S | Sched. | Schedule Deliveries | click a target; greyed: "No chopper attached" |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

No commands: Generator (GN), Extraction Plate (EP), Industrial Powerplant (IP), Missile Turret (MTT), Outpost (OT), First Aid Tent (FAT), Mine (ME).

## Syndicate

### Units

#### Guard (GD)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | EMP | EMP Grenade | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Agent (AG)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | T1 | Build Tunnel | place it; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Drop | Drop Off Resources | click a target; Shift queues |
| D | Repair | Repair | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Grenadier (GR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Sonic | Sonic Grenade | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Assault Bike (AB)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Refr. | Refract | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Shadebringer (SBR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Refr. | Refract | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | Cover | Cover On |  |
| X | Stop | Stop | Shift queues |
| C | Sludge | Sludge On |  |

#### Laser Battery (LB)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Deploy | Deploy | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | Ampl. | Amplify |  |
| X | Stop | Stop | Shift queues |

#### Laser Battery (Deployed) (LBD)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Undep. | Undeploy | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | Ampl. | Amplify |  |
| X | Stop | Stop | Shift queues |
| C | Relay | Relay | click a target |

#### Subterranean Transport (STR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| R | Burrow | Burrow | Shift queues |
| F | Unload | Unload All | Shift queues |
| X | Stop | Stop | Shift queues |

#### Subterranean Transport (Burrowed) (STB)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| R | Surf. | Surface | Shift queues |
| F | Unload | Unload All | Shift queues |
| X | Stop | Stop | Shift queues |

#### Phantom (PHM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Refr. | Refract | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Specter (SPR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Refr. | Refract | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| F | Base | Return to Base | Shift queues |
| X | Stop | Stop | Shift queues |

#### Prism (PRM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| R | Thrust | Thrust | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

### Buildings

#### Tunnel (T1)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Upgr. | Upgrade Tunnel |  |
| W | Expand | Expand Tunnel | opens a menu |
| W → Q | HI | Build Hideout | place it |
| W → W | OL | Build Optics Lab | place it |
| W → E | CP | Build Chemical Plant | place it |
| W → R | VT | Build Vault | place it; Requires a Hideout |
| W → A | VA | Build Vehicle Assembly | place it; Requires a Chemical Plant; needs a Tier 2 Tunnel |
| W → S | FE | Build Forge | place it; Requires a Vehicle Assembly; needs a Tier 2 Tunnel |
| W → D | NC | Build Null Chamber | place it; Requires a Hideout; needs a Tier 2 Tunnel |
| W → F | AA | Build Aerospace Assembly | place it; Requires a Forge; needs a Tier 3 Tunnel |
| W → X | OC | Build Orbital Command | place it; Requires an Aerospace Assembly; needs a Tier 3 Tunnel |
| W → C | LT | Build Laser Turret | place it; Requires an Optics Lab |
| E | Eject | Eject | opens a menu |
| E → Q | AG | Eject Agent |  |
| E → W | GD | Eject Guard |  |
| E → E | GR | Eject Grenadier |  |
| E → R | AB | Eject Assault Bike |  |
| E → A | SBR | Eject Shadebringer |  |
| E → S | LB | Eject Laser Battery |  |
| E → D | STR | Eject Subterranean Transport |  |
| E → F | PHM | Eject Phantom |  |
| E → X | SPR | Eject Specter |  |
| E → C | PRM | Eject Prism |  |
| X | Cancel | Cancel Operation |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it. In the Eject menu too, which stays open. Each unit you eject goes there once out, as a new unit goes to its building's rally point; with none, it walks a grid unit out and waits. A unit an expansion trains follows that expansion's rally point instead.

**Before it is finished:** X Cancel Construction.

#### Hideout (HI)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | AG | Train Agent |  |
| W | GD | Train Guard | Requires an Optics Lab |
| E | GR | Train Grenadier | Requires a Chemical Plant |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Optics Lab (OL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | LW L1 | Research Laser Weapons Level 1 | then Laser Weapons Level 2; then Laser Weapons Level 3 |
| W | Ref | Research Refract | Requires a Vehicle Assembly |
| E | HDB | Research High-Density Batteries | Requires a Vehicle Assembly |
| R | PC | Research Precision Collimators | Requires an Aerospace Assembly; Requires an Orbital Command |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Construction.

#### Chemical Plant (CP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | EW L1 | Research Explosive Weapons Level 1 | then Explosive Weapons Level 2; then Explosive Weapons Level 3 |
| W | PT | Research Pressurized Tanks | Requires a Vehicle Assembly; Requires a Vault |
| E | CC | Research Concussive Charges | Requires a Vault |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Construction.

#### Vehicle Assembly (VA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | AB | Train Assault Bike |  |
| W | SBR | Train Shadebringer | Requires a Vault |
| E | LB | Train Laser Battery | Requires an Optics Lab |
| R | STR | Train Subterranean Transport | Requires a Forge |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Forge (FE)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | CS L1 | Research Combat Suits Level 1 | then Combat Suits Level 2; then Combat Suits Level 3 |
| W | AC L1 | Research Armored Chassis Level 1 | then Armored Chassis Level 2; then Armored Chassis Level 3 |
| E | HF L1 | Research Hardened Fuselages Level 1 | then Hardened Fuselages Level 2; then Hardened Fuselages Level 3 |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Construction.

#### Null Chamber (NC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Pre | Research Premonition |  |
| W | Urg | Research Urgency |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Construction.

#### Aerospace Assembly (AA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | PHM | Train Phantom | Requires an Optics Lab |
| W | SPR | Train Specter | Requires a Vault; Requires a Chemical Plant |
| E | PRM | Train Prism | Requires an Orbital Command |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Orbital Command (OC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | RBo | Research Reserve Boosters |  |
| W | WFO | Research Wide-Field Optics |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Construction.

No commands: Laser Turret (LT), Vault (VT).

## Cults

### Units

#### Recruit (RT)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Basic | Basic Construct | opens a menu |
| W → Q | RH | Build Recruitment Hall | place it; Shift queues |
| W → W | SE | Build Storage | place it; Shift queues |
| W → A | AY | Build Armory | place it; Shift queues; Requires a Storage |
| W → S | GS | Build Gunworks | place it; Shift queues; Requires an Armory |
| W → D | GA | Build Garrison | place it; Shift queues; Requires an Armory |
| W → X | AR | Build Altar | place it; Shift queues; Requires a Storage |
| E | Adv. | Advanced Construct | opens a menu |
| E → A | JU | Build Junkyard | place it; Shift queues; Requires an Armory |
| E → S | GP | Build Grease Pit | place it; Shift queues; Requires a Junkyard |
| E → D | AP | Build Airstrip | place it; Shift queues; Requires a Junkyard |
| E → F | SH | Build Scrap Hangar | place it; Shift queues; Requires an Airstrip |
| E → X | TE | Build Temple | place it; Shift queues; Requires an Altar |
| E → C | CL | Build Cathedral | place it; Shift queues; Requires a Temple |
| E → V | SR | Build Shrine | place it; Shift queues; Requires a Temple |
| A | Attack | Attack | click a target; Shift queues |
| S | Assist | Assist Construction | click a target; Shift queues |
| D | Repair | Repair | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Militant (MT)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Gunner (GU)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Disciple (DE)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Shroud | Shroud | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | Mirage | Mirage | Shift queues |
| X | Stop | Stop | Shift queues |

#### Seeker (SKR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | LastR. | Last Resort | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Sparrow (SW)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| F | LastR. | Last Resort | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Hand of Heaven (HOH)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Smite | Smite Payload |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Prayer-mobile (PM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Insp. | Inspire | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | Suppr. | Suppress | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Pilgrim (PG)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Drop | Paradrop | click a target; Shift queues |
| F | Unload | Unload All | Shift queues |
| X | Stop | Stop | Shift queues |

#### Bastion (BA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| F | Eject | Eject All |  |
| X | Stop | Stop | Shift queues |

### Buildings

#### Recruitment Hall (RH)

| Keys | Button | Command | Notes |
|---|---|---|---|
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Armory (AY)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Plain | Plain Recruits | opens a menu |
| Q → Q | MT | Train Militant |  |
| Q → W | GU | Train Gunner | Requires a Gunworks |
| Q → A | Rel. | Release |  |
| W | Const. | Constitution Recruits | opens a menu, the same as Q's |
| E | Metab. | Metabolism Recruits | opens a menu, the same as Q's |
| R | Both | Both Recruits | opens a menu, the same as Q's |
| A | Eject | Eject All |  |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Gunworks (GS)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | GT L1 | Research Gun Tuning Level 1 | then Gun Tuning Level 2, Requires a Junkyard; then Gun Tuning Level 3, Requires a Grease Pit |
| W | LB | Research Long Barrels |  |
| A | Plain | Release one Plain Recruit |  |
| S | Const. | Release one Constitution Recruit |  |
| D | Metab. | Release one Metabolism Recruit |  |
| F | Both | Release one Both Recruit |  |
| X | Cancel | Cancel Upgrade |  |
| V | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Garrison (GA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| A | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Junkyard (JU)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Plain | Plain Recruits | opens a menu |
| Q → Q | SKR | Build Seeker |  |
| Q → W | HOH | Build Hand of Heaven |  |
| Q → E | PM | Build Prayer-mobile | Requires a Temple |
| Q → R | BA | Build Bastion | Requires a Grease Pit |
| Q → A | Rel. | Release |  |
| W | Const. | Constitution Recruits | opens a menu, the same as Q's |
| E | Metab. | Metabolism Recruits | opens a menu, the same as Q's |
| R | Both | Both Recruits | opens a menu, the same as Q's |
| A | Eject | Eject All |  |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Grease Pit (GP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | WA L1 | Research Welded Armor Level 1 | then Welded Armor Level 2; then Welded Armor Level 3 |
| W | AP L1 | Research Aircraft Plating Level 1 | then Aircraft Plating Level 2, Requires a Scrap Hangar; then Aircraft Plating Level 3, Requires a Scrap Hangar |
| E | Blight | Research Blight Payload |  |
| R | LastR. | Research Last Resort |  |
| A | Plain | Release one Plain Recruit |  |
| S | Const. | Release one Constitution Recruit |  |
| D | Metab. | Release one Metabolism Recruit |  |
| F | Both | Release one Both Recruit |  |
| X | Cancel | Cancel Upgrade |  |
| V | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Airstrip (AP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Plain | Plain Recruits | opens a menu |
| Q → Q | SW | Build Sparrow |  |
| Q → W | PG | Build Pilgrim | Requires a Scrap Hangar |
| Q → A | Rel. | Release |  |
| W | Const. | Constitution Recruits | opens a menu, the same as Q's |
| E | Metab. | Metabolism Recruits | opens a menu, the same as Q's |
| R | Both | Both Recruits | opens a menu, the same as Q's |
| A | Eject | Eject All |  |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Scrap Hangar (SH)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | SC | Research Second Chance |  |
| W | RF | Research Reliable Frames |  |
| A | Plain | Release one Plain Recruit |  |
| S | Const. | Release one Constitution Recruit |  |
| D | Metab. | Release one Metabolism Recruit |  |
| F | Both | Release one Both Recruit |  |
| X | Cancel | Cancel Upgrade |  |
| V | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Altar (AR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | RT | Recruit | opens a menu |
| Q → Q | Plain | Unaugmented | opens a menu |
| Q → Q → Q | Const. | Enhanced Constitution |  |
| Q → Q → W | Metab. | Improved Metabolism |  |
| Q → Q → E | Both | Both Augmentations |  |
| Q → Q → A | Rel. | Release |  |
| Q → W | Const. | Enhanced Constitution only | opens a menu |
| Q → W → W | Metab. | Improved Metabolism |  |
| Q → W → A | Rel. | Release |  |
| Q → E | Metab. | Improved Metabolism only | opens a menu |
| Q → E → Q | Const. | Enhanced Constitution |  |
| Q → E → A | Rel. | Release |  |
| Q → R | Both | Fully augmented | opens a menu |
| Q → R → A | Rel. | Release |  |
| W | MT | Militant | opens a menu, the same as Q's |
| E | GU | Gunner | opens a menu, the same as Q's |
| R | DE | Disciple | opens a menu, the same as Q's |
| A | Eject | Eject All |  |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Temple (TE)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | EC L1 | Research Enhanced Constitution Level 1 | then Enhanced Constitution Level 2, Requires a Cathedral; then Enhanced Constitution Level 3, Requires a Shrine |
| W | IM L1 | Research Improved Metabolism Level 1 | then Improved Metabolism Level 2, Requires a Cathedral; then Improved Metabolism Level 3, Requires a Shrine |
| E | Fervor | Research Fervor |  |
| R | Empow. | Research Empowerment | Requires a Shrine |
| A | Plain | Release one Plain Recruit |  |
| S | Const. | Release one Constitution Recruit |  |
| D | Metab. | Release one Metabolism Recruit |  |
| F | Both | Release one Both Recruit |  |
| X | Cancel | Cancel Upgrade |  |
| V | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

#### Cathedral (CL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Plain | Plain Recruits | opens a menu |
| Q → Q | DE | Train Disciple |  |
| Q → A | Rel. | Release |  |
| W | Const. | Constitution Recruits | opens a menu, the same as Q's |
| E | Metab. | Metabolism Recruits | opens a menu, the same as Q's |
| R | Both | Both Recruits | opens a menu, the same as Q's |
| A | Eject | Eject All |  |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Construction, C Set Rally Point.

#### Shrine (SR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Persev | Perseverance | click a target |
| W | Empow. | Empowerment | click a target |
| A | Plain | Release one Plain Recruit |  |
| S | Const. | Release one Constitution Recruit |  |
| D | Metab. | Release one Metabolism Recruit |  |
| F | Both | Release one Both Recruit |  |
| V | Eject | Eject All |  |

**Before it is finished:** X Cancel Construction.

No commands: Storage (SE).

## Colonists

### Units

#### Drone (DR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Deploy | Deploy | place it; Shift queues |
| S | Drop | Set Drop-off Location | click a target |
| X | Stop | Stop | Shift queues |

#### Legionnaire (Sabre) (SL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Conv. | Convert to Legionnaire (Rifle) |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Legionnaire (Rifle) (RL)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Conv. | Convert to Legionnaire (Sabre) |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Slinger (Missile) (SLM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Conv. | Convert to Slinger (Rifle) |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Slinger (Rifle) (SLR)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Conv. | Convert to Slinger (Missile) |  |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Observer (OB)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Lancer (LC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Transporter (TP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | Trans | Transport | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Talon (TA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues; greyed: "Not available for this unit" |
| X | Stop | Stop | Shift queues |

#### Demolisher (DM)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Warden (WD)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | AtkGnd | Attack Ground | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Shield Battery (SB)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues |
| E | Hold | Hold Position | Shift queues |
| R | Overc. | Overcharge | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | Stasis | Stasis Shield | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Psion (PSI)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| R | Disab. | Disable | click a target; Shift queues |
| A | Attack | Attack | click a target; Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| D | Pres. | Preservation | Shift queues |
| F | Anchor | Phase Anchor | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

#### Carrier (CA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Move | Move | click a target; Shift queues |
| W | Rev. | Reverse | click a target; Shift queues; greyed: "Not available for this unit" |
| E | Hold | Hold Position | Shift queues |
| S | Patrol | Patrol | click a target; Shift queues |
| F | Launch | Launch Talons | click a target; Shift queues |
| X | Stop | Stop | Shift queues |

### Buildings

#### Beacon (BN)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | Basic | Warp In (Basic) | opens a menu |
| Q → Q | EN | Warp In Egress Node | place it |
| Q → W | RP | Warp In Robo Portal | place it |
| Q → E | BP | Warp In Bio Portal | place it |
| Q → A | AF | Warp In Alloy Furnace | greyed: "Not available yet" |
| Q → S | ER | Warp In Essence Refinery | greyed: "Not available yet" |
| Q → D | FR | Warp In Flux Reactor | greyed: "Not available yet" |
| W | Adv. | Warp In (Advanced) | opens a menu |
| W → Q | EE | Warp In Exophysics Engine | place it |
| W → W | SK | Warp In Skysling | place it; Requires an Exophysics Engine |
| W → E | FC | Warp In Fusion Core | place it |
| W → R | PT | Warp In Plasma Turret | place it; Requires a Fusion Core |
| W → A | RA | Warp In Relay Array | place it |
| W → S | NS | Warp In Navigation Spire | place it |
| W → D | PA | Warp In Psionic Amplifier | place it |
| W → F | SA | Warp In Structural Analyzer | place it |

**Before it is finished:** X Cancel Deployment.

#### Egress Node (EN)

| Keys | Button | Command | Notes |
|---|---|---|---|
| F | Drones | Select Returning Drones | shown while Drones return to it |

**Before it is finished:** X Cancel Warp In.

#### Robo Portal (RP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | DR | Train Drone |  |
| W | OB | Train Observer | Requires a Relay Array |
| E | TP | Train Transporter | Requires a Relay Array |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Warp In, C Set Rally Point.

#### Bio Portal (BP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | SL | Train Legionnaire (Sabre) |  |
| W | SLM | Train Slinger (Missile) | Requires an Exophysics Engine |
| E | PSI | Train Psion | Requires a Psionic Amplifier |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |
| V | Upgr. | Upgrade to Heavy Portal |  |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

**Before it is finished:** X Cancel Warp In, C Set Rally Point.

#### Exophysics Engine (EE)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | AG L1 | Research Antimatter Generators Level 1 | then Antimatter Generators Level 2; then Antimatter Generators Level 3 |
| W | FC | Research Field Catalysts |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Fusion Core (FC)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | SG L1 | Research Shield Generators Level 1 | then Shield Generators Level 2; then Shield Generators Level 3 |
| W | EW L1 | Research Energy Weapons Level 1 | then Energy Weapons Level 2; then Energy Weapons Level 3 |
| E | PD | Research Plasma Drills |  |
| R | PC | Research Power Cells |  |
| A | SS | Research Stasis Shield |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Relay Array (RA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | LLC | Research Low-Latency Control |  |
| W | WS | Research Wideband Sensors |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Navigation Spire (NS)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | ChA | Research Charge Accelerators |  |
| W | HF | Research Hangar Fabricators |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Psionic Amplifier (PA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | PR | Research Psionic Resonance |  |
| W | Pre | Research Preservation |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Structural Analyzer (SA)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | AS L1 | Research Adaptive Suits Level 1 | then Adaptive Suits Level 2; then Adaptive Suits Level 3 |
| W | AP L1 | Research Adaptive Plating Level 1 | then Adaptive Plating Level 2; then Adaptive Plating Level 3 |
| E | ASp L1 | Research Adaptive Spaceframes Level 1 | then Adaptive Spaceframes Level 2; then Adaptive Spaceframes Level 3 |
| R | CS | Research Compact Storage |  |
| X | Cancel | Cancel Upgrade |  |

**Before it is finished:** X Cancel Warp In.

#### Heavy Portal (HV)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | LC | Train Lancer |  |
| W | SB | Train Shield Battery | Requires a Fusion Core; Requires a Structural Analyzer |
| E | WD | Train Warden | Requires an Exophysics Engine |
| R | DM | Train Demolisher | Requires a Structural Analyzer |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |
| V | Upgr. | Upgrade to Star Portal |  |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

#### Star Portal (SP)

| Keys | Button | Command | Notes |
|---|---|---|---|
| Q | TA | Train Talon |  |
| W | CA | Train Carrier | Requires a Navigation Spire |
| X | Cancel | Cancel Production |  |
| C | Rally | Set Rally Point | click a target |

**Right-click** sets its rally point, on the ground or on an object; on the building itself, it clears it.

No commands: Skysling (SK), Plasma Turret (PT).

<!-- generated: controls, end -->

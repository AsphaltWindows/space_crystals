# Replays and golden hashes

Read this when you touch replay files, saves, the state hash or the golden replays.

## Replays and golden hashes

A replay file is `sc_sim::Replay` as JSON: `ticks_per_second` (the simulation rate it was played at, `TICKS_PER_SECOND`
when recorded; a file without it was recorded at 16, `RATE_OF_A_REPLAY_WITHOUT_ONE`), `scenario` (the map in its file
format and the game setup, game options included), `inputs` (the `TickInputs` of every tick: `inputs[t]` is what the
step from tick `t` to `t + 1` applied) and `checkpoints` (`{"tick", "hash"}`: `Sim::state_hash` at the end of that tick,
ascending). The client writes it with one line per tick (`replay::replay_json`), as the golden files are; a file without
`checkpoints` still plays, unchecked. A replay of another rate than this build's is refused (`core/scale.md >
SimulationFrame`): its inputs, one a tick, would play at the wrong speed. `Replay::check_rate` says so with a
`WrongRate` naming both rates, which `Replay::run_checked` returns as `ReplayError::Rate` and the client's `load_replay`
as its error.

- **Checkpoints** (`sc_sim::replay`): `Replay::record_checked` notes one at tick 0 and every `CHECKPOINT_INTERVAL`
  (64) ticks, and `Replay::checkpoint` one at the last tick (the client, whenever it writes the file).
  `Replay::verify(&sim)` compares a sim played back to some tick with that tick's checkpoint, and
  `Replay::run_checked` plays a whole replay that way. A `Desync { tick, expected, actual, previous }` names the first
  checkpoint that differs and the one before it, which matched: the game diverged in between.
- **Recording** (`crates/game/src/replay/record.rs`): every game the client plays is recorded, not the map editor, its
  play-tests or a playback. The file is `--record`'s, else `replays/<UTC date>_<time>_<map>.json` under the working
  directory (git-ignored; `_2`, `_3`, … when taken). It is written when the game starts, every `AUTOSAVE_TICKS` (10 s)
  of game time, at the end of the game (complete, with a checkpoint of its last tick: `Recorder::is_finished`,
  `core/game_rules.md > End of Game`) and when the app exits (window closed, Ctrl+C, a QA run's end), atomically
  (`files::write_atomically`), so a crash loses a few seconds at most. QA runs record only with `--record`;
  `--no-record` turns recording off. Should the sim be replaced (`SimRes::generation`), the recording ends there.
  Each game keeps its own replay (the Director's call): a Restart from the playtest menu writes the
  recording complete to its last tick (`Recorder::close`) and records the new game to a file of its own
  (`RecordingNames`): `replays/<UTC date>_<time>_<map>.json` of its start, or with `--record <stem>.json`
  `<stem>.restart1.json`, `<stem>.restart2.json`, … beside it.
- **Saved games** (`core/game_flow.md > Replays > Saving`): every game started from the Custom Game screen is
  recorded into `replays/` (`AppConfig::menu_recordings`, the `MenuRecordings` resource; none with `--no-record` and in
  QA runs), named by the local date and time it started, `2026-12-12 14-30-05.json` (`replay::local_now`, from the
  `jiff` crate: the sim reads no clock; `replay::saved_path`, `_2`, `_3`, … when taken). The recording closes at the end
  of the game, at Quit and at Restart, which gives the local player's leave first, so a game left early ends where it
  was left, in the leaver's defeat. `--game`'s and `--record`'s naming is unchanged.
- **Replay info** (`sc_sim::ReplayInfo`, `Replay::info`, optional: a replay saved before it loads with none; the sim
  and the state hash never read it): the start's local date and time, the map's name, each player's name, faction (the
  rolled one), computer profile and result (`GameResult`: Victory, Defeat or Draw from the `Outcome`; none while the game
  has no outcome), and the end tick. The recorder sets it at the launch and brings it up to date at every save.
  `replay_json` writes the rate and then the info first, on a line each, so `replay::read_head(path)` reads them from
  the file's first lines without parsing or running the replay (`read_info` the info alone): the list of replays uses
  that.
- **Playback** (`--replay` or the main menu's Load Replay, `crates/game/src/replay/playback.rs`; started by
  `front_end::launch::start_playback`, ended by the viewer's Leave: `docs/architecture/front-end.md > Load Replay and
  the replay viewer`): the game starts from the replay's scenario with its game options, and each step applies the recorded inputs of its tick and nothing else. The local player can't give
  commands: the command UI's input set (`CommandUiSystems::Input`) doesn't run, and anything else pending is dropped.
  It pauses at the end, or where its game ended (a recording made outside the client may go on after it). The game
  is checked against the checkpoints at tick 0 and after every step; the first desync
  is logged as an error, fails a QA run (exit code 1) and shows in red in the top bar, and the playback goes on.
  Controls (Game context, placeholder keys): K pauses and resumes, `.` plays one tick and pauses, `-` and `=`
  step through the speeds ×0.5, ×1, ×2, ×4 and max (`playback::SPEEDS`; `--fast` starts at max), F2 switches the
  player and F3 the fog, also when the recorded game had no debug commands (the selection's and the fog's own
  systems allow them while a `Playback` runs). The top bar shows `"Replay x2", ", paused"`
  or `", end", and "Tick n / end"`. Screenshots, `--exit-at-tick`, `--dump-state`, `--input-script` (to press the
  playback keys), `--windowed` and `--headless` work with it; a windowless playback ends at the replay's end unless
  told otherwise. To check a replay quickly: `cargo run -- --replay <file> --headless --fast`.
- **Golden hashes** (`crates/sim/tests/golden/`: the games in `units.rs`, `gdo.rs`, `colonists.rs`, `syndicate.rs`,
  `cults.rs`, `cults_bastion.rs`, `garrison.rs`, `bunker.rs`, `altar.rs`, `temple.rs`, `shroud.rs`, `shrine.rs`,
  `air.rs`, `anti_air.rs`, `vehicles.rs`, `hand_of_heaven.rs`, `prayer_mobile.rs`, `syndicate_vehicles.rs`, `drones.rs`,
  `defense.rs`, `factory.rs`, `syndicate_air.rs`, `artillery.rs`, `syndicate_null_chamber.rs`, `mirage.rs`,
  `airfield.rs`, `syndicate_sludge.rs`, `syndicate_smoke.rs`, `syndicate_transport.rs`, `syndicate_burrow.rs`,
  `syndicate_specter.rs`, `dragonflies.rs`, `supplies.rs`, `start_jitter.rs` and `main.rs`, the recording and the comparison in
  `harness.rs`): sixty-eight games, a 3v3 duel, a 40-unit AttackMove battle, a 12-unit group move through a choke, a
  patrol that meets an enemy, a chase lost in the fog, three Peacekeepers that raise their Riot Shields
  (`Command::Ability`; one turns back half-way), walk up to a Guard under fire and lower them to kill it, and
  `gdo_opening` (`dev_skirmish` from its real start, to 2:45; player 1 plays the fastest clean Barracks and rallies ten
  Peacekeepers to player 2's crystal field, where they destroy four plates, while player 2 plates its field and builds
  Generators), the Colonists' `colonists_opening` and `colonists_vs_gdo` (below), the Syndicate's `syndicate_opening`
  and `syndicate_vs_gdo` (below), the Cults' `cults_opening` and `cults_vs_syndicate` (below), `cults_garrison` (below),
  `cults_bastion` (the Bastion built, boarded, driven and brought down; `tests/bastion/`), `cults_altar` (below),
  `cults_temple` (below), `cults_shroud` (below), `cults_shrine` (below), `cults_air` (below), `gdo_anti_air` (below),
  `cults_vehicles` (below), `hand_of_heaven` (below), `cults_prayer_mobile` (below), `syndicate_vehicles` (below),
  `gdo_drones` (below), `gdo_defense` (below), `gdo_vehicles` (below), `gdo_bunker` (below), `syndicate_air` (below),
  `gdo_artillery` (below), `syndicate_null_chamber` (below), `cults_mirage` (below), `gdo_air` (below),
  `syndicate_sludge` (below), `syndicate_transport` (below), `syndicate_burrow`, `syndicate_specter`, `gdo_dragonflies`
  (below), `gdo_supplies` (below), `gdo_research` (below), `gdo_labs` (below), `syndicate_research`, `cults_research`,
  `colonists_research` (below), `syndicate_grenade` (below) and `start_jitter` (below), are
  blessed as replays with a checkpoint every 32 ticks and at the end, in `crates/sim/tests/golden/<name>.json`. Another,
  `area_attacks`, is a unit test (`combat/projectiles/golden.rs`), as it plays test throwers (`combat::testing`):
  grenades in flight, blasts over a hidden Hideout and a group, an Attack Ground. Its file is
  `tests/golden/test_defs/area_attacks.json`, out of the client's playback of `tests/golden/*.json`, which knows only
  the game's types. The test plays each game from its definition, checks that the definition still is the blessed one,
  and compares the checkpoints; a mismatch fails with the first diverging tick and the last one that matched. A game may
  not end before its last tick, where the client's playback would stop. Each game also asserts what it is about, at its
  end (`expect`: one side of the duel is gone, the group passed the choke, …) and along the way (`during`: the shielded
  Peacekeepers held their fire), so a re-bless can't hide a broken game. `gdo_opening`'s players play by script (a
  `Script`, here two `testing::build_order`s), which gives their commands before each step from the game as it is and
  checks what it saw at the end: both players' books balance every step, the patch of a destroyed plate keeps what it
  held until a plate covers it again, player 2's income falls (210 crystals in the 9 s before its first plate fell, 130
  in the last 9) and it is not defeated. Its commands are recorded like the others', so the file plays back without the
  script; as they follow the game, they are compared after the checkpoints, not as its definition. The Colonists' games
  play `dev_skirmish` with player 1 as the Colonists, by `testing::colonists::skirmish`: in `colonists_opening` (to
  2:08) player 1 gathers, trains Drones, deploys, warps in a Bio Portal on its first Beacon, trains two Sabre
  Legionnaires and converts the first; in `colonists_vs_gdo` (to 3:00) it trains eight Sabres and converts each to a
  Rifle Legionnaire to wait east of the Bio Portal, while player 2 plays `gdo_opening`'s Barracks line and sends its ten
  Peacekeepers to player 1's field in two waves of AttackMove: the Colonists' Shields take hits and units die on both
  sides. Both players' books balance every step, the Drones' deliveries included, and every command the scripts give is
  one the gate takes. In `colonists_tech_buildings` (to 0:55, on a test map) six Beacons warp in the six tech buildings
  while four Drones gather. In `colonists_skysling` (to 1:20, on a test map) a Beacon warps in an Exophysics Engine and,
  once it stands, another a Skysling, which shoots down a Dragonfly. In `colonists_observer` (to 1:20, on a test map) a
  Robo Portal beside a Relay Array trains an Observer, which flies to a hidden enemy mine and reveals it to a Rifle
  Legionnaire that then attacks it. In `colonists_plasma_turret` (to 1:30, on a test map) a Beacon warps in a Fusion
  Core and, once it stands, another a Plasma Turret, which shoots down an enemy Peacekeeper walking into its range. In
  `colonists_star_portal` (to 2:42, on a test map) a Heavy Portal upgrades to a Star Portal and trains a Talon, which,
  ordered again after each pass, shoots down an enemy Dragonfly. In `colonists_slinger` (to 0:56, on a test map) a Bio
  Portal beside an Exophysics Engine trains two Slingers (Missile); one fires its salvos at a Dragonfly, the other
  converts to a Slinger (Rifle) and shoots a Peacekeeper. In `colonists_transporter` (to 1:15, on a test map) a Robo
  Portal beside a Relay Array trains a Transporter, which, moving on, pulls a Lancer from afar with a Transport
  Shift-queued after its move, then a Drone with one cast at once; both arrive beside it. In `colonists_demolisher` (to
  2:05, on a test map) a Heavy Portal beside a Structural Analyzer trains a Demolisher, which burns down a Missile
  Turret from beyond its range. In `colonists_warden` (to 1:53, on a test map) a Heavy Portal beside an Exophysics
  Engine trains a Warden, whose torpedoes shoot down a Dragonfly and blast two Peacekeepers together. In
  `colonists_shield_battery` (to 3:20, on a test map) a Heavy Portal beside a Fusion Core and a Structural Analyzer
  trains a Shield Battery, which Overcharges a Lancer under a Peacekeeper's fire, its passive Regeneration Field
  speeding the Shields round it, and holds another Peacekeeper in stasis. In `colonists_psion` (to 1:30, on a test map)
  a Bio Portal beside a Psionic Amplifier trains a Psion, which Disables an enemy Raptor, launches a Phase Anchor and
  Shifts to it, Preservations itself with a Move queued either side of the cast (the stasis drops the one behind it) and
  fights a Peacekeeper in melee. In `colonists_carrier` (to 1:00, on a test map) a Star Portal beside a Navigation Spire
  trains a Carrier and, rallied on it, two Talons that board it as they come out, while two more Enter it; charged one
  at a time aboard, they launch in a stream on an enemy Raptor and board again, a Dragonfly-hit Talon repaired aboard
  and the Shield Regeneration Aura's gain checked either side of its edge; a launch on a Peacekeeper stops as it leaves
  sight, and the Carrier, sent over Rocketmen, dies and throws out its two Talons overcharged. The Syndicate's games
  play `dev_skirmish` with player 1 as the Syndicate, by `testing::syndicate::skirmish`: in `syndicate_opening` (to
  2:15) its Agents gather the patch 3 GU from the crystal hatch, the Hideout, rallied on it, trains four more, the third
  of them builds a second Tunnel with the starting Supply, is ejected by it and gathers Supplies, and the first Tunnel
  expands an Optics Lab; in `syndicate_vs_gdo` (to 3:19.6, where it ends) six Guards follow behind the Optics Lab, the
  Hideout's rally point cleared so that they stay in the Tunnel Network, four of them ejected by the second Tunnel to
  hold the top of the plateau's west ramp, while player 2 plays the same Barracks line with sixteen Peacekeepers, sent
  in waves of six to the Syndicate's Tunnel nearest them: Guards and Peacekeepers die, the second Tunnel falls, then the
  first, which leaves the Hideout and the Optics Lab neutral, strands the two Guards in the network and defeats player
  1; the game is over in its last tick, as the client's playback stops where a game ends. Both players' books balance
  every step, and player 1's Supplies too (`testing::syndicate::SupplyBooks`). The Cults' games play `dev_skirmish` with
  player 1 as the Cults, by `testing::cults::skirmish`: in `cults_opening` (to 2:45) its Recruits are dealt to the
  field, and the line builds a second Storage, a second Hall east of the hill (100% Effectiveness) and an Armory, and
  trains four Militants; in `cults_vs_syndicate` (to 3:02.1, where it ends) it builds the Armory first, then a
  Gunworks,
  and trains eight Militants and three Gunners (first step) of the Recruits it has no seat for, which attack-move in a
  wave to player 2's Tunnel, while player 2 plays the Syndicate: two Agents, an Optics Lab, a Laser Turret from the
  Tunnel's ExpandMenu and four Guards at its patch. The Syndicate's units and turret kill the eight Militants and two
  Gunners, and the Tunnel falls, which defeats player 2. Both players' books balance every step, player 2's Supplies
  too. In
  `cults_garrison` (to 0:40, on a test map) three Militants and a Gunner go into a Garrison through its door, and four
  Agents and two Grenadiers attack-move onto it: the four fire from the footprint, farther than either, and kill an
  Agent; the Grenadiers' blasts land on it and hurt no one inside (`during`, every tick); one brings it down, and the
  four come out alive and unhurt and kill the other two Agents, then fall to the Grenadiers' blasts, which land on
  all four together where the Garrison stood (a Storage keeps player 1 in the game). In `cults_altar` (to 1:03.0, on
  a test map, debug commands on for the Cults' 100 Space Crystals) three Militants go into an Altar, which queues one
  order of each type: they come out in ticks 295, 391 and 583 with MaxHP 65, 35 and 55 at full HP (`during`), and the
  Agents, attack-moving onto them from 0:47.5 on, outlast all three Militants (the last falls in tick 2011). In
  `cults_temple`
  (to 0:28.1, on a test map, debug commands on for the research's 100 Space
  Crystals) six Recruits staff a Temple, which queues Enhanced Constitution Level 1 at tick 160 and completes it 320
  frames on, in tick 479, while three Enhanced Constitution Militants fight three Agents: every Militant has 85 MaxHP
  from that tick and 20 HP more, its damage kept (`during`); one falls all the same, and the two others kill the Agents.
  In `cults_shroud` (to 0:24.75, on a test map) six Militants hold under three Disciples' circles, and three Guards
  and a
  Grenadier attack-move onto them: the outer two Disciples, 8 grid units apart, channel Shroud from tick 1; the middle
  one channels at tick 110, which joins the two clouds and releases both buffers at once, each over its own circle,
  stops at 224, its circle lingering until 272 (linger, which moved this golden and no other), which splits the cloud
  and releases the joint buffer over its three circles, and joins them again at 312; the outer two run dry at 356,
  their circles gone at 404, the middle one at 575, gone at 623. While a unit is under a cloud every hit on it is a
  release,
  and at each of those ticks every buffer goes at once (`during`). The third Guard and the Grenadier turn onto
  Militant 4 and Disciple 2 at tick 482, and Militants 6, 7 and 9 attack-move onto the Grenadier at 620; every unit of
  player 1's falls, Disciple 2 the last at tick 774, and player 2's four stand when the game ends at 0:24.75.
  In `cults_mirage` (to 1:50.0, on a test map) a Disciple casts Mirage in tick 1 and
  sends its north and east illusions into two Syndicate Guards' fire, which kills them before the second cast, each
  hit on
  an illusion twice a Guard's (`during`); back to 50 energy, the Disciple casts again at 3220, which removes the two
  left (no death) and makes four more, walks into the Guards' fire and dies at 3382, its new illusions removed with
  it.
  In `cults_shrine` (to 1:28, on a test map) eight Recruits go into a Shrine at tick 1 and charge it 2 energy a second
  once all are in; three Agents attack-move onto three Militants at tick 1040, and the middle ones of both sides fall
  together; at tick 1360 the Shrine casts Perseverance over the four Militants left, two of them wounded: each heals
  0.125 HP a tick after the tick's hits for 480 ticks, up to its MaxHP, the Agents in the circle get nothing, and the
  four kill the two Agents; at tick 2144 it casts Empowerment on a Disciple, whose energy rises 1.5 a second for 640
  ticks
  (`during`, every tick, with the Shrine's energy). In `cults_air` (to 1:47.9, on a test map, debug commands on for
  the
  three Sparrows' 225 Space Crystals) three Recruits go into an Airstrip, which queues three Sparrows: each takes off in
  its tick, the Recruit inside the longest first, over the runway's B end on its takeoff run (`during`), and circles the
  rally point; at tick 2160 the three attack-move onto a Militant and a Guard behind it (spawned for player 2, the
  Syndicate: the two infantry that hit air), and strafe them: they kill the Militant, which hits them back, and hit the
  Guard; all three fall, the last in tick 3447; every hit of the game is a Sparrow's on them or theirs on a Sparrow.
  In `gdo_anti_air` (to
  1:27.5, on a test map, debug commands on for player 1's 450 Space Crystals) the Deployment Center builds an Arsenal
  and places it as it is ready, the Barracks refusing W until then, and the Barracks trains three Rocketmen, each out in
  its tick (`during`); at tick 1640 they walk within range of two Sparrows of player 2's, spawned on Hold, circling, and
  fire normal missiles, whose bursts each hurt a Sparrow for 9.6 to 11.5 of its 40 HP (re-blessed for the design's
  bursts of 100 over 32 su); at tick 1886 the three walk on, lock onto one Sparrow and,
  Shift-queued, onto the other, and each falls to the first of three locked missiles, each a whole burst of 49.7 on its
  centre, the second landing in the same frame and the third on nothing; every
  missile of the game is a Rocketman's at a Sparrow, normal before the locks and locked after, and no burst, all in the
  air, hits the Rocketmen under them. In `cults_vehicles` (to 1:06.1, on a test map, debug commands on for the two
  Seekers' 150 Space Crystals) four Recruits go into a Junkyard, which queues two Seekers, each of the two Recruits
  inside the longest of those left: each comes out in its tick half inside the middle of side C, facing west, the first
  of its Recruits, the second gone (`during`), and drives to the rally point (re-blessed: the Junkyard has its default
  rally point, 3 grid units out of side C, until the game sets its own in tick 192); at tick 1520 the two attack-move
  onto two Militants and two Guards behind them (player 2's, the
  Syndicate), firing their turrets on the move: they kill the two Militants and the Guard, which attacks Seeker 4 from
  tick 1848 and falls in tick 2114; every hit of the game is a Seeker's on them or theirs on a Seeker. In
  `hand_of_heaven` (to 1:05.6, on a
  test map, debug commands on for its 150 Space Crystals) three Recruits go into a Junkyard, which queues a Hand of
  Heaven (W) once they are in: it comes out in its tick, the Recruit inside the longest, the other two gone (`during`),
  and drives to the default rally point; at tick 1240 it is ordered to attack player 2's Deployment Center 20 grid
  units
  west, drives into range and shells it from 13.8 grid units off, beyond its own sight and the Deployment Center's,
  which only a Recruit on Hold beside it sees: two missiles 300 ticks apart, each of 549.7 (600 less PointArmor 1 for
  each 576 su² of the footprint the circle covers), which player 2 sees nothing of until the first lands (the reveal); in
  the tick after the second launch it is sent back to the rally point and drives off while the missile flies, which then
  brings the Deployment Center down; every hit of the game is the Hand of Heaven's on it. In `cults_prayer_mobile` (to
  1:54, on an open test map) a Prayer-mobile casts Inspire at tick 1601, its 75 energy reached, by four Recruits as
  they set off for player 2's Temple: they walk 5.625 su a tick and punch it every 19 ticks while it lasts (10 s);
  another casts Suppress at tick 3201 over a fight between three of player 1's Militants and six
  of player 2's Recruits charging them: the Militants and the Recruits in its arc, of both players, land no hit from 4
  ticks after the cast (a punch already under way, `BLOW`) to the end of its 4 s, and fight on after. In
  `syndicate_vehicles` (to 1:40.3, on an open test map, debug commands on for player 1's Tier 2 and its 625 Space
  Crystals) a Tunnel expands a Vehicle Assembly behind a Chemical Plant (960 frames), which trains three Assault Bikes
  into the Tunnel Network: the first, with no rally point, is ejected by hand, the other two auto-ejected by a surface
  rally point in the tick each is finished, each out of Side A's exit path, facing north (`during`); at tick 2522 they
  AttackMove onto four Guards on Hold in a block, shell them from beyond the Guards' range, the first round's blast
  hitting all four, and kill them all by tick 3204 without a hit on a Bike. In `gdo_drones` (to 1:35, on a test map,
  debug commands on for player 1's Supply) a Barracks trains a Drone Operator for 100 Space Crystals and 1 Supply, and
  its four drones end each in its own way: the first explodes on a group of player 2's Peacekeepers, the second falls
  past its leash and explodes there, the third runs out of battery, and the fourth falls with its operator, which the
  Peacekeepers kill; between them the operator buys each next drone once the last has ended. In `gdo_defense` (to 1:34,
  debug commands on for player 1's Space Crystals) a Deployment Center places a Radar Station, which scans three
  Sparrows holding to the east, and a Defense System, which builds two Missile Turrets; the second takes player 1 to 70
  generated for 80 consumed as the Sparrows raid the base, so that the turrets fire slowed, banking a share of each
  tick, and the station's cooldown runs slow, until a third Generator placed mid-fight brings both back to full speed;
  the turrets' homing missiles bring the three down without a miss, and the station scans again in tick 2600, its
  cooldown over at the end of 2594, a second later than at full Power. In `gdo_vehicles` (to 1:40, debug commands on for
  player 1's Space Crystals and 2 Supplies) a Factory trains two Raptors and two Twisters, which drive out of side B and
  park round its default rally point, the first on it and each other at the free spot nearest it, then attack-move onto
  four Recruits and two Sparrows: the Raptors' missiles kill the Recruits, the Twisters' machine guns, which hit air
  alone, the Sparrows, all six down by 1:33 (the design's repositioning backs a Raptor up from a Recruit
  inside the circles it turns on). In `syndicate_air` (to 1:33.75, on an open test map, debug commands on for
  player 1's Tier 3 and its 725 Space Crystals) a Tunnel expands a Forge behind its Vehicle Assembly while its Aerospace
  Assembly, behind an Optics Lab, trains three Phantoms into the Tunnel Network: the first two, with no rally point, are
  ejected together and come out over the air exit door 16 ticks apart, rising there for 32 ticks, the two at once for
  16; a surface rally point set then auto-ejects the third in the tick it is finished (`during`: each out over the
  door, its rise begun). They AttackMove onto two of the GDO's Peacekeepers on Hold, whose attacks can't reach them,
  and a
  Sparrow, which lands the only hit on them, and kill all three with their Universal lasers; sent home, each flies to
  the air entry door and descends into it for 32 ticks, the door letting one down every 16 at most, two at once, and all
  three end inside. In `gdo_artillery` (to 1:43.125, on an open test map, debug commands on for player 1's 250 Space
  Crystals and 5 Supplies) a Factory, with Advanced Mechanics, trains an Artillery Rig, which drives to a point on a
  Move and deploys there on a Shift-Deploy, in tick 1416; an Attack given while it deploys is held, and a Shift-Move
  queued behind it dropped as it deploys (`SimEvent::OrderDropped`). Deployed, it shells three Militants on Hold 10 grid
  units off, out of its own sight, which a Peacekeeper on Hold spots: five shells, 208 frames apart, kill the first (its
  Attack) and the third, which it picks by itself; the second, out of the Peacekeeper's sight, it never fires at. It
  undeploys in tick 2800, holds a Move given meanwhile, mobile again 96 frames on, and drives off on it. In
  `syndicate_null_chamber` (to 1:02.6, on an open test map, debug commands on for player 1's Tier 2 and its 200 Space
  Crystals, auto-targeting off) a Tunnel expands a Null Chamber behind its Hideout while five Guards walk in; finished
  at tick 962, it serves them four at a time (none done before it, four 2 s after it, the fifth 2 s later), and the
  five, ejected at 1122, come out buffed in the order they went in, each until its exit's tick plus 640. Three of the
  GDO's Peacekeepers on Hold attack a sixth Guard, which stayed out, and two buffed ones, and the six kill them: a hit
  takes 5.4 HP of a buffed Guard and 7 of the other (`during`: 8 and 6 of them), and each buff ends in the 639th tick
  after its Guard's exit. In `gdo_air` (to 1:40, on an open test map, debug commands on for player 1's 150 Space
  Crystals and 2 Supplies) three Hornets are rebased onto an Airfield and land on its first three slots, and the
  Airfield trains a fourth, which appears landed on the last and stays there, with no rally point (`during`: on its
  slot, down). The four lift off together and AttackMove onto twelve of the Cults' Recruits on Hold, which can't hit
  air, and their missiles' bursts hit up to six at once; out of ammo, each flies home by itself, lands on the first slot
  free in id order, rearms its five missiles in 320 ticks and stays landed (`during`: all four home, full and idle, the
  tick before each raid). The second raid kills the rest; sent home (F), all four end landed and rearmed, every landing
  and take-off counted (`expect`). In `syndicate_sludge` (to 0:51.25, on an open test map, a debug command on for
  player
  1's Tier 2, auto-targeting off) two Shadebringers, A on the line y = 420 and B on y = 484, lay their trails east side
  by side, B switching its Sludge off in tick 320 and A's tank empty before it goes in; four of the GDO's Peacekeepers
  walking south across them are slowed, each
  1.2 su a tick at most while it holds the slow, and arrive after a fifth that crosses none; A backs up over its own
  trail,
  slowed; B drives into the Tunnel laying, its Sludge switched off as it goes in, and A after it, slowed by B's trail;
  the Vault refills both tanks at once, 10 a second, until both are full (`during`: every new patch at its layer's
  trail point or, the tick it comes to stand, on the way there from its trail's head, none on the ground past 10 s;
  each tank drained by how far its layer moved each tick). In `syndicate_transport` (to 1:36.8, on an open test map,
  debug commands for
  player 1's Tier 2 and its 200 Space Crystals, auto-targeting off) a finished Vehicle Assembly trains a Subterranean
  Transport behind a finished Forge, inside the network in tick 801; ejected, it takes four Guards aboard one by one,
  drives through a line of three of the GDO's Peacekeepers on Hold, crushing each, and its Unload All, queued after the
  move, puts the four out round it in one tick; two board it again, it drives into the Tunnel with them (`during`: the
  EjectMenu lists it alone) and is ejected again, loaded, once its transit delay is over; six Peacekeepers kill it in
  tick 2773, and its two passengers die with it, in its tick, where it was (`expect`: player 1's Tunnel Space in use 4,
  then 7 from the Train on, then 2, the two Guards left). In `gdo_airlift` (to 1:21, on an open test map, auto-targeting
  off) four of the GDO's Peacekeepers sent onto a hovering Supply Chopper make it land where it hovers (tick 34), board
  in ticks 35 and 37 and see it take off by itself in tick 37; an Unload All at a point across the map (tick 800) flies
  it there, and in tick 1266 it lands, puts all four out round it and takes off in the same tick (`expect`). In
  `gdo_bunker` (on an open test map, debug commands on for player 1's 100 Space Crystals, and a Generator of player 1's
  far off, so that the Bunker's fall doesn't defeat it) a Field Engineer builds a Bunker from inside its site and comes
  out through its door; four Peacekeepers go in, the one with its shield raised lowering it, fire on four Agents that
  AttackMove onto it, and come out alive inside its footprint when a debug command removes it (`during`, `expect`). In
  `gdo_dragonflies` (to 1:46, on an open test map, debug commands on for player 1's 375 Space Crystals and 4 Supplies)
  the Deployment Center constructs Propulsion Labs and places it at tick 801, and the Airfield, its W refused until
  then, trains a Dragonfly, which appears landed on the last slot (`during`: down, there); three Dragonflies rebased
  onto it land on the others by their landing approach. The four lift off straight up and AttackMove head on at four of
  the Cults' Sparrows, which hit back: a missile each, two Sparrows down; out of ammo, each flies home by itself,
  lands and rearms in 128 frames (`during`: all four home, full and idle, before each lift-off). A sortie lifts them off
  to circle a point in the north-west; sent home (F), they land from there, every landing and take-off counted
  (`expect`). In `gdo_supplies` (to 2:20, on an open test map, debug commands on for player 1's 3000 Space Crystals,
  their starting Supply kept) the GDO's starting Supply trains a Field Engineer; the Deployment Center constructs a
  Supply Tower, placed with its free chopper down on it (`during`), scheduled on a far station: the chopper waits,
  touches down there in the tick after each of its two deliveries and drops the 4 off at home. The chopper the Tower
  trains attaches to a Tower the map placed, scheduled on a near station a Syndicate Agent picks up at too, and takes
  what the Agent hasn't claimed (2, then 3 of a delivery it waited over); a Drone Operator is trained with a Supply the
  runs brought (`expect`: every landing, load and payment, the bank at 12 Supplies). In `gdo_research` (to 1:15, debug
  commands on) the Arsenal queues Missile Weapons 1 and the Career Campus Shield Training, paid; a Raptor hits a
  Disciple (no armour) for 14 until the first completes and 16 after, and a Peacekeeper's Raise is refused with
  `Reject::RequiresTech` until the second does, and goes up after (`during`, `expect`). In `gdo_labs` (to 2:36, debug
  commands on) the Propulsion Labs queues Automated Rearming and Expanded Cargo Bay, both paid
  (`factions/gdo/structures/propulsion_labs.md > Research`): a Hornet that has emptied its five missiles on a raid
  rearms at the Airfield in 320 frames before the first completes and 160 after, and a Supply Chopper takes four
  Peacekeepers of nine before the second completes, another eight after, a ninth staying outside
  (`factions/gdo/units/supply_chopper.md > Cargo`). In `syndicate_research` (to 2600 ticks, debug commands on) two
  Optics Labs queue Laser Weapons 1 and Refract, paid (`factions/syndicate/structures/optics_lab.md > Research`): a
  Guard hits a Disciple (no armour) for 8 until the first completes and 10 after, and a Shadebringer's Refract press
  is
  refused with `Reject::RequiresTech` until the second does, then cast: refracted and hidden from player 2 for its 128
  frames (`factions/syndicate/units/shadebringer.md > Refract (ability)`). In `cults_research` a Gunworks queues Gun
  Tuning 1 with no Recruit inside (`factions/cults/structures/gunworks.md > Research`): its progress stays at 0; one
  Recruit enters and it gains one frame a tick, two more and three, one released and two
  (`core/tech_and_research.md > Research > Faction Exceptions`); a Militant hits a Disciple for 4 before it completes
  and 5 after. In `colonists_research` a Fusion Core researches Energy Weapons 1, 2 and 3 in turn
  (`factions/colonists/structures/fusion_core.md > Research`), each level refused with `Reject::RequiresTech` until the
  one before completes, and a Rifle Legionnaire hits a Disciple for 10, 11, 12 and 13; a second Fusion Core researches
  Stasis Shield, and a Shield Battery's press is refused until it completes and casts after
  (`factions/colonists/units/shield_battery.md > Stasis Shield`). In `syndicate_grenade` (to 0:35, debug commands on)
  two Guards throw their Sonic Grenades at a clump of four Grenadiers with a Shadebringer at its centre (the Grenadiers
  20 su east and west of it and 52 su north and south), one at once and
  one Shift-queued behind a move (`factions/syndicate/units/guard.md > Sonic Grenade (ability)`): each burst slows
  the Grenadiers in its circle for exactly 160 frames and never the vehicle, R is refused with `Reject::NoSonicGrenade`
  after
  the throw, and the first Guard, in the Tunnel Network with a Vault (`factions/syndicate/structures/vault.md`),
  comes out carrying its grenade and throws it again (`during`, `expect`). In `start_jitter` (to 0:20, the option `SimConfig::start_jitter` on, seed 7) twelve Peacekeepers are ordered as one group to a point due east at tick 4 and re-ordered while walking to a point to the north-east at tick 44 (`systems/units.md > StrideMovement > Rules`, Start jitter): the draws of both orders include waits of 0, 1 and 2 ticks, each unit stands until tick 4 plus its wait and sets off then, from tick 44 each walks on along its old path for its wait without turning and then turns, each new order is the unit's at once, and at the end all stand idle within 2 tiles of the point. The ignored `tests/skirmish_soak.rs` plays
  the Colonists' two players for 10 minutes, twice, until player 1's field runs out: the movement invariants and the
  books every tick, no dangling id, no order stuck in one step beyond a bound (a waiting Drone re-checks within 1 s
  once its patch is free), the field's 12000 crystals all delivered, no game end, and the hash every 64 ticks equal over
  both runs and the replay (`cargo test -p sc_sim --release --test sim_game skirmish_soak -- --ignored --nocapture`
  prints what it saw: the longest step of each order, each Drone's longest gap between deliveries, the losses). Any
  change to the sim's rules or state changes the hashes: when the change is intended, re-bless and commit the files with
  it:

  ```sh
  SC_BLESS=1 cargo test -p sc_sim golden
  ```

  The suite runs in well under a second in debug. The golden files are replays, so the client plays them:
  `cargo run -- --replay crates/sim/tests/golden/duel_3v3.json` (the camera starts over the map's middle, or where
  the game sets it: the Colonists' games start it over player 1's base).

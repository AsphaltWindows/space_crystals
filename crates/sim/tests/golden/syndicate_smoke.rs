//! The Shadebringer's Cover golden game (`factions/syndicate/units/shadebringer.md > Cover (toggle)`,
//! `core/vision.md`): a Shadebringer lays a wall of smoke between a Guard and a Peacekeeper that sees it, which loses
//! sight of it behind the wall and sees it again once the wall clears. Auto-targeting is off: nobody fights.

use std::cell::RefCell;

use sc_sim::DebugCommand;
use sc_sim::SimConfig;
use sc_sim::defs::PatchKind;

use super::*;

/// Player 1's Shadebringer, which drives east along y = 768 with its Cover on, and its Guard south of that line.
const LAYER: ObjectId = ObjectId(1);
const GUARD: ObjectId = ObjectId(2);
/// The Cover goes on and the layer sets off; it switches it off well past the Guard.
const ON: Tick = 2;
const OFF: Tick = 150;
/// The game's last tick, once the wall has cleared.
const END: Tick = 400;

/// The ticks in which the Peacekeeper's player saw the Guard, and the most smoke on the ground.
#[derive(Default)]
struct Seen {
    seen: Vec<Tick>,
    most_smoke: usize,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
}

fn cover(on: bool) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Ability {
            units: vec![LAYER],
            ability: Ability::Cover { on },
        },
    }
}

/// Player 1 (the Syndicate) has a Shadebringer in the west on y = 768 and a Guard at (800, 918); player 2 (the GDO), a
/// Peacekeeper at (800, 618), which sees the Guard. At [`ON`] the Shadebringer switches its Cover on and drives east,
/// laying a wall of smoke 64 su across between them: the Peacekeeper's player no longer sees the Guard, nor the wall's
/// tiles. At [`OFF`] the Cover goes off; each piece lasts 12 s, and once the wall by the Guard has cleared, the Guard is
/// seen again.
pub(crate) fn syndicate_smoke() -> Game {
    let builder = ScenarioBuilder::new(&open(40, 24))
        .faction(P1, Faction::Syndicate)
        .faction(P2, Faction::Gdo)
        .spawn(
            ObjectKind::Shadebringer,
            Some(P1),
            SpawnAt::Point(Vec2::new(200.0, 768.0)),
        )
        .spawn(ObjectKind::Guard, Some(P1), SpawnAt::Point(Vec2::new(800.0, 918.0)))
        .spawn(PK, Some(P2), SpawnAt::Point(Vec2::new(800.0, 618.0)));
    let commands = vec![
        (1, player_debug(DebugCommand::SetAutoTargeting { on: false })),
        (ON, cover(true)),
        (
            ON,
            order(P1, [LAYER.0], OrderKind::Move(Target::Point(Vec2::new(2200.0, 768.0)))),
        ),
        (OFF, cover(false)),
    ];
    Game {
        scenario: builder.config(SimConfig::DEBUG).build(),
        commands,
        script: None,
        end: END,
        during: |tick, sim| {
            if tick == 1 {
                SEEN.set(Seen::default());
            }
            SEEN.with_borrow_mut(|seen| {
                let guard = sim.object(GUARD).expect("the Guard");
                if sim.vision().sees(P2, guard) {
                    seen.seen.push(tick);
                }
                seen.most_smoke = seen.most_smoke.max(sim.patches().count(PatchKind::Smoke));
            });
        },
        expect: |sim| {
            SEEN.with_borrow(|seen| {
                assert!(seen.most_smoke > 30, "a wall of {} pieces", seen.most_smoke);
                assert_eq!(seen.seen.first(), Some(&1), "seen at first");
                let hidden: Vec<Tick> = (1..=END).filter(|tick| !seen.seen.contains(tick)).collect();
                assert!(hidden.len() > 100, "hidden behind the wall for {} ticks", hidden.len());
                let (first, last) = (hidden[0], hidden[hidden.len() - 1]);
                assert_eq!(hidden.len() as Tick, last - first + 1, "hidden once, for one stretch");
                assert!(last < END, "seen again once the wall cleared");
            });
            assert!(sim.patches().is_empty(), "every piece gone");
        },
    }
}

fn player_debug(command: DebugCommand) -> PlayerCommand {
    PlayerCommand {
        player: P1,
        command: Command::Debug(command),
    }
}

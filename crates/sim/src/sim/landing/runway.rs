//! The runway landing in the game (`landing::Spot::Runway`; `systems/mechanics/aircraft_landing.md > Runway`,
//! `factions/cults/units/pilgrim.md > On the runway`), for the aircraft whose type lands on runways
//! (`LandingDef::runway`), on a runway that takes them (`landing::runway`: its def's ends and occupancy).
//!
//! - **The flight** ([`Sim::fly_to_runway`], in the landing step): its order (`OrderKind::Land`) flies it there. Of the
//!   runway's occupancy, those on it keep their places, then those flying to it take the rest, in id order. One that
//!   takes none circles over the structure's centre until one is free, as a Glider with no free spot at its base does
//!   (`factions/cults/units/pilgrim.md > On the runway`, Landing; `systems/mechanics/aircraft_landing.md > Vertical`).
//! - **Lining up**: it flies to the runway's line, `Air::approach_gu` before its threshold (the middle of the end its
//!   aircraft appear over, `production::Runway::threshold`), then by its landing approach (`Mover::approach_to`) onto
//!   the threshold, where it faces along the runway and its landing begins. **Placeholder (not in the design: where and
//!   how it lines up)**.
//! - **The touch-down** (`Mover::touchdown`, `movement::approach::touch_down`): in its landing time it slows along the
//!   runway, toward its far end, from the threshold to its spot (where a new aircraft appears,
//!   `production::Runway::start`),
//!   an air target until it is down; then the landed rules hold (`crate::landing`).
//! - **The take-off** (`landing::lift_off`): any order but a Land on that runway takes it off on the take-off run
//!   (`Mover::takeoff`), which holds its orders until the run's end (`Object::holds_orders`).
//! - **Production** (`Sim::take_off`): while the runway holds as many as it may, a finished aircraft waits inside at
//!   100%; one whose type lands on runways appears landed on it ([`Sim::appears_landed`]).

use super::glide_home;
use crate::ids::ObjectId;
use crate::landing::{self, Landing, Spot, User};
use crate::math;
use crate::mover::{Approach, MoveGoal, Touchdown};
use crate::production::Runway;
use crate::progress::Progress;
use crate::ruleset::rules;
use crate::sim::Sim;
use crate::units::gu;

impl Sim {
    /// The flights of `users` to structure `at` to land on its `runway`, which holds `occupancy` landed aircraft at a
    /// time (module docs), as the landing step leaves them (`Sim::step_landings`).
    pub(super) fn fly_to_runway(&mut self, at: ObjectId, runway: Runway, occupancy: u32, users: &[User]) {
        let Some(centre) = self.objects.get(&at).map(|o| o.pos) else {
            return;
        };
        let landed = users.iter().filter(|user| user.on == Some(at)).count();
        let mut room = usize::try_from(occupancy).map_or(usize::MAX, |most| most.saturating_sub(landed));
        let threshold = runway.threshold();
        let lineup = (self.map).clamp_point(threshold - runway.along() * gu(rules().tuning.air.approach_gu));
        let reach = rules().tuning.air.landing_reach_su;
        let tick = self.tick;
        for user in users.iter().filter(|user| user.home == Some(at) && user.on.is_none()) {
            let takes = room > 0;
            room = room.saturating_sub(1);
            let Some(o) = self.objects.get_mut(&user.id) else {
                continue;
            };
            let (Some(def), Some(half)) = (landing::def_of(o.kind), o.def().half_extents()) else {
                continue;
            };
            let near = o.pos.distance_squared(threshold) <= reach * reach;
            let Some(mover) = o.mover.as_mut() else {
                continue;
            };
            if !takes {
                glide_home(mover, None, centre, tick);
                continue;
            }
            let on_final = mover.approach == Some(Approach::Flying) && mover.goal == MoveGoal::Point(threshold);
            if mover.is_over() && near {
                mover.stop();
                let to = runway.start(half);
                mover.touchdown = Some(Touchdown {
                    from: o.pos,
                    to,
                    run: runway.takeoff(),
                });
                o.facing = math::vector_angle(runway.along());
                o.landing = Some(Landing {
                    at: Spot::Runway(at),
                    descent: Progress::new(def.landing_ticks),
                    rearm: None,
                });
            } else if mover.orbit == Some(lineup) {
                mover.approach_to(threshold, tick);
            } else if !on_final && mover.goal != MoveGoal::Point(lineup) {
                mover.go_to(MoveGoal::Point(lineup), None, tick);
            }
        }
    }

    /// `factions/cults/units/pilgrim.md > On the runway`: "**A new Pilgrim appears landed on the runway** and **stays
    /// there until it is given an order**": unit `unit`, which has just come out of `building` over its `runway`
    /// (`Sim::take_off`), is down there if its type lands on runways, facing along it, with no run and no rally order.
    /// Returns whether it is.
    pub(in crate::sim) fn appears_landed(&mut self, building: ObjectId, unit: ObjectId, runway: Runway) -> bool {
        let Some(o) = self.objects.get_mut(&unit) else {
            return false;
        };
        let Some(def) = landing::def_of(o.kind).filter(|def| def.runway) else {
            return false;
        };
        let (pos, run) = (o.pos, runway.takeoff());
        let Some(mover) = o.mover.as_mut() else {
            return false;
        };
        mover.touchdown = Some(Touchdown {
            from: pos,
            to: pos,
            run,
        });
        o.landing = Some(Landing {
            at: Spot::Runway(building),
            ..landing::down_on(building, def.landing_ticks)
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use crate::combat::object_domain;
    use crate::command::Command;
    use crate::defs::{Domain, ObjectKind};
    use crate::ids::{ObjectId, PlayerId};
    use crate::landing::{self, Spot};
    use crate::math;
    use crate::orders::{OrderKind, Target};
    use crate::production::Runway;
    use crate::scenario::SpawnAt;
    use crate::testing::{ScenarioBuilder, TestSim};
    use crate::units::TilePos;

    const P1: PlayerId = PlayerId(1);
    const AIRSTRIP: ObjectId = ObjectId(1);
    const PILGRIM: ObjectId = ObjectId(2);
    const OTHER: ObjectId = ObjectId(3);

    /// Where production puts a new Pilgrim on the Airstrip's runway (`Runway::start`): over its B end, facing C.
    const ON_RUNWAY: Vec2 = Vec2::new(976.0, 704.0);

    fn scenario(pilgrim: Vec2) -> TestSim {
        ScenarioBuilder::new(&format!("{}\n", ".".repeat(30)).repeat(22))
            .spawn(ObjectKind::Airstrip, Some(P1), SpawnAt::Tile(TilePos::new(12, 10)))
            .spawn(ObjectKind::Pilgrim, Some(P1), SpawnAt::Point(pilgrim))
            .spawn(ObjectKind::Pilgrim, Some(P1), SpawnAt::Point(Vec2::new(300.0, 1200.0)))
            .start()
    }

    fn game() -> TestSim {
        let mut t = scenario(Vec2::new(1500.0, 300.0));
        t.run_until(1);
        t
    }

    fn runway(t: &TestSim) -> Runway {
        Runway::of(t.sim().object(AIRSTRIP).unwrap()).expect("the Airstrip's runway")
    }

    fn order(t: &mut TestSim, id: ObjectId, kind: OrderKind) {
        let tick = t.sim().tick() + 1;
        let (units, queue) = (vec![id], false);
        t.at(tick, P1, Command::Order { units, kind, queue });
        t.run_until(tick);
    }

    fn landing_of(t: &TestSim, id: ObjectId) -> Option<landing::Landing> {
        t.sim().object(id).and_then(landing::of)
    }

    fn until(t: &mut TestSim, ticks: u32, done: impl Fn(&TestSim) -> bool) {
        for _ in 0..ticks {
            if done(t) {
                return;
            }
            t.step();
        }
        assert!(done(t), "within {ticks} ticks");
    }

    /// As production puts it there (`Sim::take_off`): over the runway's B end, facing C, then landed.
    fn landed() -> TestSim {
        let mut t = scenario(ON_RUNWAY);
        let runway = runway(&t);
        let half = ObjectKind::Pilgrim.def().half_extents().unwrap();
        assert_eq!(runway.start(half), ON_RUNWAY);
        let o = t.sim_mut().objects.get_mut(&PILGRIM).unwrap();
        o.facing = math::vector_angle(runway.along());
        o.prev_facing = o.facing;
        assert!(t.sim_mut().appears_landed(AIRSTRIP, PILGRIM, runway));
        t.run_until(1);
        t
    }

    /// `factions/cults/units/pilgrim.md > On the runway`: "it flies to **that** Airstrip and lands on its runway
    /// (lining up
    /// and touching down along it, toward C; [...] 32 frames [...]; an air target meanwhile)"; then a ground target
    /// that
    /// holds fire (`systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`).
    #[test]
    fn ordered_onto_its_airstrip_a_pilgrim_lines_up_and_lands_along_the_runway_in_32_frames() {
        let mut t = game();
        let runway = runway(&t);
        order(&mut t, PILGRIM, OrderKind::Land(AIRSTRIP));
        until(&mut t, 3000, |t| landing_of(t, PILGRIM).is_some());
        let o = t.sim().object(PILGRIM).unwrap();
        assert_eq!(landing_of(&t, PILGRIM).unwrap().at, Spot::Runway(AIRSTRIP));
        assert_eq!(o.pos, runway.threshold(), "over the runway's B end");
        assert!(
            (math::facing_vector(o.facing) - runway.along()).length() < 1e-4,
            "lined up, facing C"
        );
        let mut last = o.pos;
        for frame in 1..32 {
            t.step();
            let o = t.sim().object(PILGRIM).unwrap();
            assert!(!landing::down(o), "frame {frame}");
            assert_eq!(
                object_domain(o),
                Domain::Air,
                "frame {frame}: an air target while it lands"
            );
            assert!(
                (o.pos - last).dot(runway.along()) > 0.0,
                "frame {frame}: along the runway, toward C"
            );
            last = o.pos;
        }
        t.step();
        let o = t.sim().object(PILGRIM).unwrap();
        let half = ObjectKind::Pilgrim.def().half_extents().unwrap();
        assert!(landing::down(o), "down in 32 frames");
        assert_eq!(o.pos, runway.start(half), "where a new one appears");
        assert_eq!(object_domain(o), Domain::Ground, "a ground target");
        assert!(!crate::aircraft::may_fire(o), "it holds fire");
        t.step();
        let orders = t.sim().object(PILGRIM).unwrap().orders.as_ref().unwrap();
        assert!(orders.is_idle(), "the order ends once it is down");
    }

    /// `factions/cults/units/pilgrim.md > On the runway`: "**A new Pilgrim appears landed on the runway** and **stays
    /// there until it is given an order**".
    #[test]
    fn a_new_pilgrim_appears_landed_on_the_runway_and_stays_there() {
        let mut t = landed();
        let at = t.sim().object(PILGRIM).unwrap().pos;
        t.run_until(t.sim().tick() + 200);
        let o = t.sim().object(PILGRIM).unwrap();
        assert_eq!(
            landing_of(&t, PILGRIM).map(|landing| landing.at),
            Some(Spot::Runway(AIRSTRIP))
        );
        assert!(landing::down(o));
        assert_eq!(o.pos, at, "it stays");
    }

    /// "**Takeoff**: **any order** (a Move, a Drop, etc.) makes it **take off along the runway** toward its C end, as
    /// the
    /// Sparrow does, and then carry the order out" (`factions/cults/units/pilgrim.md > On the runway`); "an order given
    /// during the run waits for its end" (`systems/mechanics/aircraft_landing.md > Runway`).
    #[test]
    fn a_move_takes_it_off_along_the_runway_and_waits_for_the_runs_end() {
        let mut t = landed();
        let runway = runway(&t);
        let behind = runway.threshold() - runway.along() * 300.0;
        order(&mut t, PILGRIM, OrderKind::Move(Target::Point(behind)));
        let o = t.sim().object(PILGRIM).unwrap();
        assert!(o.landing.is_none(), "it takes off");
        assert_eq!(object_domain(o), Domain::Air, "an air target during the run");
        assert!(o.holds_orders(), "on its take-off run");
        let facing = o.facing;
        let end = runway.takeoff().end;
        let start = t.sim().tick();
        while t.sim().object(PILGRIM).unwrap().holds_orders() {
            assert_eq!(
                t.sim().object(PILGRIM).unwrap().facing,
                facing,
                "straight along the runway"
            );
            assert!(t.sim().tick() < start + 200, "the run ends");
            t.step();
        }
        let o = t.sim().object(PILGRIM).unwrap();
        assert!((o.pos - end).dot(runway.along()) >= 0.0, "past the C end");
        assert_ne!(o.facing, facing, "then it turns for its Move");
    }

    /// "An Airstrip holds **one landed Pilgrim** at a time; a Pilgrim sent to an occupied runway circles over it until
    /// the
    /// runway is free (designer's reading)" (`factions/cults/units/pilgrim.md > On the runway`).
    #[test]
    fn a_second_pilgrim_sent_onto_the_occupied_runway_circles_over_it_until_it_is_free() {
        let mut t = landed();
        let centre = t.sim().object(AIRSTRIP).unwrap().pos;
        order(&mut t, OTHER, OrderKind::Land(AIRSTRIP));
        for _ in 0..600 {
            t.step();
            assert!(landing_of(&t, OTHER).is_none(), "the runway is taken");
        }
        let o = t.sim().object(OTHER).unwrap();
        assert_eq!(
            o.mover.as_ref().unwrap().orbit,
            Some(centre),
            "it circles over the Airstrip"
        );
        order(&mut t, PILGRIM, OrderKind::Move(Target::Point(Vec2::new(200.0, 200.0))));
        until(&mut t, 3000, |t| landing_of(t, OTHER).is_some());
        assert_eq!(landing_of(&t, OTHER).unwrap().at, Spot::Runway(AIRSTRIP));
    }

    /// "aircraft landed on a structure when it is destroyed are **destroyed with it** (e.g. a Pilgrim on an Airstrip,
    /// with its passengers)" (`systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`).
    #[test]
    fn a_pilgrim_landed_on_the_airstrip_dies_with_it() {
        let mut t = landed();
        t.sim_mut().remove_objects(&[AIRSTRIP]);
        assert!(t.sim().object(PILGRIM).is_none(), "destroyed with it");
        assert!(t.sim().object(OTHER).is_some(), "the one in the air flies on");
    }
}

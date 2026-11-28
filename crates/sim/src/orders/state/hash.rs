//! The state hash of the behaviours' working state (`hash.rs`): every field, destructured, so that a new one doesn't
//! compile until it is hashed. The fields added after M2 are hashed only while set, so that a state without them
//! hashes as it did before they existed (the goldens stand); but `AttackOrder::seen`, which took the place of M2's
//! last seen position (slice M3-L3, design change 0200), is hashed where that was.

use super::*;
use crate::hash::{StateHash, StateHasher};

impl StateHash for Pursuit {
    fn hash(&self, h: &mut StateHasher) {
        let Pursuit {
            target,
            chasing,
            repositioning,
        } = self;
        target.hash(h);
        chasing.hash(h);
        // (M6-S6a) Only while set, as `AttackOrder`'s: a pursuit that never repositioned hashes as before the field
        // existed.
        if let Some(spot) = repositioning {
            h.tag(1);
            spot.hash(h);
        }
    }
}

fn hash_ignored(ignored: &Ignored, h: &mut StateHasher) {
    match ignored {
        None => h.tag(0),
        Some((id, until)) => {
            h.tag(1);
            id.hash(h);
            until.hash(h);
        }
    }
}

impl StateHash for Auto {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Auto::Watching { ignored } => {
                h.tag(0);
                hash_ignored(ignored, h);
            }
            Auto::Engaging {
                pursuit,
                origin,
                answering,
            } => {
                h.tag(1);
                pursuit.hash(h);
                origin.hash(h);
                if *answering {
                    h.tag(1);
                }
            }
            Auto::Returning => h.tag(2),
        }
    }
}

impl StateHash for AttackOrder {
    fn hash(&self, h: &mut StateHasher) {
        let AttackOrder {
            chasing,
            seen,
            remembered,
            on_hold,
            backing_off,
            too_close,
            repositioning,
        } = self;
        chasing.hash(h);
        // (M3-L3) In the place of the last-seen position and the walk there, which design change 0200 removed.
        seen.hash(h);
        // (M3-R, M3-L2) Only while set, as `Mover::momentum` (`mover/hash.rs`): an Attack that never went for a
        // remembered target, waited behind a Riot Shield nor had its target inside its MinRange hashes as if the
        // fields didn't exist. A state with one differs from the same state without by its tag and value.
        if *remembered {
            h.tag(1);
        }
        if let Some(follow) = on_hold {
            h.tag(2);
            follow.hash(h);
        }
        if let Some(from) = backing_off {
            h.tag(3);
            from.hash(h);
        }
        if *too_close {
            h.tag(4);
        }
        // (M6-S6a) Design change 0454, the same way.
        if let Some(spot) = repositioning {
            h.tag(5);
            spot.hash(h);
        }
    }
}

impl StateHash for Approach {
    fn hash(&self, h: &mut StateHasher) {
        let Approach {
            moving,
            parked,
            remembered,
        } = self;
        moving.hash(h);
        parked.hash(h);
        // (M3-R) Only while set, as `AttackOrder`'s.
        if *remembered {
            h.tag(1);
        }
    }
}

impl StateHash for Leg {
    fn hash(&self, h: &mut StateHasher) {
        let Leg {
            to,
            reference,
            planned,
            marching,
            engaged,
            walking,
            resumed,
            rejected,
            chase,
        } = self;
        to.hash(h);
        reference.hash(h);
        planned.hash(h);
        marching.hash(h);
        engaged.hash(h);
        // (M3-L4) In the place of the target the leg gave up on for a while, which design change 0230's reach rule
        // replaced: a leg that never rejected an enemy hashes as it did.
        h.tag(0);
        // (M3-L2) Only while set, as `AttackOrder`'s.
        if !walking.is_empty() {
            h.tag(1);
            walking.hash(h);
        }
        if *resumed {
            h.tag(2);
        }
        // (M3-L4) Design change 0230, the same way.
        if !rejected.is_empty() {
            h.tag(3);
            h.len(rejected.len());
            for judged in rejected {
                judged.hash(h);
            }
        }
        if let Some(judged) = chase {
            h.tag(4);
            judged.hash(h);
        }
    }
}

impl StateHash for Judged {
    fn hash(&self, h: &mut StateHasher) {
        let Judged {
            target,
            at,
            knowledge,
            from,
        } = self;
        target.hash(h);
        at.hash(h);
        knowledge.hash(h);
        // (M3-L5) Design change 0243, only while set, as `AttackOrder`'s: a judgement on 0230's triggers alone hashes
        // as it did.
        if let Some(from) = from {
            h.tag(1);
            from.hash(h);
        }
    }
}

impl StateHash for Patrol {
    fn hash(&self, h: &mut StateHasher) {
        let Patrol {
            origin,
            destination,
            outbound,
            failed_legs,
            leg,
        } = self;
        origin.hash(h);
        destination.hash(h);
        outbound.hash(h);
        failed_legs.hash(h);
        leg.hash(h);
    }
}

impl StateHash for GatherPhase {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            GatherPhase::ToPatch => h.tag(0),
            GatherPhase::Waiting { since } => {
                h.tag(1);
                since.hash(h);
            }
            GatherPhase::Mining { done } => {
                h.tag(2);
                done.hash(h);
            }
            GatherPhase::ToDropOff => h.tag(3),
            GatherPhase::DroppingOff { done } => {
                h.tag(4);
                done.hash(h);
            }
            GatherPhase::Delivered => h.tag(5),
            GatherPhase::AtHatch { since } => {
                h.tag(6);
                since.hash(h);
            }
        }
    }
}

impl StateHash for Gather {
    fn hash(&self, h: &mut StateHasher) {
        let Gather {
            phase,
            node,
            moving,
            retry_at,
            spot,
            ending,
        } = self;
        phase.hash(h);
        node.hash(h);
        moving.hash(h);
        retry_at.hash(h);
        spot.hash(h);
        ending.hash(h);
    }
}

impl StateHash for Behaviour {
    fn hash(&self, h: &mut StateHasher) {
        match self {
            Behaviour::Plain => h.tag(0),
            Behaviour::Attack(state) => {
                h.tag(1);
                state.hash(h);
            }
            Behaviour::Approach(state) => {
                h.tag(2);
                state.hash(h);
            }
            Behaviour::AttackMove(leg) => {
                h.tag(3);
                leg.hash(h);
            }
            Behaviour::Patrol(patrol) => {
                h.tag(4);
                patrol.hash(h);
            }
            Behaviour::Hold { target } => {
                h.tag(5);
                target.hash(h);
            }
            Behaviour::Gather(gather) => {
                h.tag(6);
                gather.hash(h);
            }
            Behaviour::Deploy(walk) => {
                h.tag(7);
                walk.hash(h);
            }
            Behaviour::Enter(Enter { walked, descent }) => {
                h.tag(8);
                walked.hash(h);
                // (M6-SD) Only while an air unit descends, under a tag of its own: an Enter without one hashes as
                // before the field existed.
                if let Some(descent) = descent {
                    h.tag(1);
                    descent.hash(h);
                }
            }
            Behaviour::AttackGround(AttackGround {
                moving,
                backing_off,
                too_close,
                repositioning,
            }) => {
                h.tag(9);
                moving.hash(h);
                // (M5-O3) Only while set, as `AttackOrder`'s: an Attack Ground that never had its location inside the
                // unit's MinRange hashes as it did before they existed.
                if let Some(from) = backing_off {
                    h.tag(1);
                    from.hash(h);
                }
                if *too_close {
                    h.tag(2);
                }
                // (M6-S6a) Design change 0460, the same way.
                if let Some(spot) = repositioning {
                    h.tag(3);
                    spot.hash(h);
                }
            }
            Behaviour::Build(walk) => {
                h.tag(10);
                walk.hash(h);
            }
            // (M5-E) A new tag, hashed only while a unit carries an Assist.
            Behaviour::Assist(SpotWork { spot }) => {
                h.tag(11);
                spot.hash(h);
            }
            // (M5-N8) A new tag, hashed only while a unit carries a Repair.
            Behaviour::Repair(work) => {
                h.tag(12);
                match work {
                    RepairWork::Spot(SpotWork { spot }) => {
                        h.tag(0);
                        spot.hash(h);
                    }
                    RepairWork::Follow(approach) => {
                        h.tag(1);
                        approach.hash(h);
                    }
                }
            }
            // (M6-GA) A new tag, hashed only while a unit deploys.
            Behaviour::VehicleDeploy(progress) => {
                h.tag(13);
                progress.hash(h);
            }
            // A new tag, hashed only while a unit thrusts.
            Behaviour::Thrust { fired } => {
                h.tag(17);
                fired.hash(h);
            }
            // (M6-R2) A new tag, 22, the Director's, hashed only while a carrier is on a Load.
            Behaviour::Load { called } => {
                h.tag(22);
                called.hash(h);
            }
            // A new tag, 32, the Director's, hashed only while a carrier is on a Drop.
            Behaviour::Drop { sent, next, skipped } => {
                h.tag(32);
                sent.hash(h);
                next.hash(h);
                skipped.hash(h);
            }
        }
    }
}

impl StateHash for SiteWalk {
    fn hash(&self, h: &mut StateHasher) {
        let SiteWalk { arrived, spot } = self;
        arrived.hash(h);
        // (M5-E) Only while set, as `AttackOrder`'s later fields: a walk to the footprint's centre hashes as it did.
        if let Some(spot) = spot {
            h.tag(1);
            spot.hash(h);
        }
    }
}

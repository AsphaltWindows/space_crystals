//! The rows of the buildings that hold units, and of the carriers, in the filter's table
//! (`super::table`).

use sc_sim::{AugmentOrder, Tech};

use super::*;

/// The rows of the events of a building that holds units, as the Tunnel stands for one in this world.
pub(super) fn rows() -> Vec<(SimEvent, [Seen; 4])> {
    let order = AugmentOrder::Both;
    vec![
        // A building that holds units, as the Tunnel stands for one here: its pool full, the unit going in,
        // coming out of its doorway, and evacuated as it goes.
        (
            SimEvent::EnterFailed {
                unit: UNIT,
                target: TUNNEL,
                full: true,
            },
            [W, N, N, N],
        ),
        (
            SimEvent::EnteredBuilding {
                unit: HELD,
                building: TUNNEL,
            },
            [W, W, N, W],
        ),
        (
            SimEvent::LeftBuilding {
                unit: UNIT,
                building: TUNNEL,
            },
            [W, W, N, W],
        ),
        (
            SimEvent::Evacuated {
                unit: UNIT,
                building: GONE,
            },
            [W, W, N, W],
        ),
        // A carrier's, as the unit stands for one here: a passenger boarding it, to whoever is shown the
        // carrier, as a unit going into a building; one unloaded, to whoever is shown the passenger, as one coming out.
        (
            SimEvent::Boarded {
                unit: HELD,
                carrier: UNIT,
            },
            [W, W, N, W],
        ),
        (
            SimEvent::Unloaded {
                unit: UNIT,
                carrier: TUNNEL,
            },
            [W, W, N, W],
        ),
        (
            SimEvent::ThrownOut {
                unit: UNIT,
                carrier: GONE,
            },
            [W, W, N, W],
        ),
        (
            SimEvent::TalonLaunched {
                unit: UNIT,
                carrier: TUNNEL,
            },
            [W, W, N, W],
        ),
        // A pool building's Release, queued and taken back: its owner's, as its production's news.
        (
            SimEvent::ReleaseQueued {
                producer: TUNNEL,
                unit: UNIT,
            },
            [W, N, N, N],
        ),
        (
            SimEvent::ReleaseCancelled {
                producer: TUNNEL,
                unit: UNIT,
            },
            [W, N, N, N],
        ),
        // An Altar's augmentation order, queued and taken back: its owner's, as its production's news.
        (
            SimEvent::AugmentQueued {
                producer: TUNNEL,
                unit: UNIT,
                order,
            },
            [W, N, N, N],
        ),
        (
            SimEvent::AugmentCancelled {
                producer: TUNNEL,
                unit: UNIT,
                order,
                refund: 50,
            },
            [W, N, N, N],
        ),
        // A Temple's research, queued, taken back and completed: its owner's, as its production's news.
        (
            SimEvent::ResearchQueued {
                producer: TUNNEL,
                tech: Tech::EnhancedConstitutionL1,
            },
            [W, N, N, N],
        ),
        (
            SimEvent::ResearchCancelled {
                producer: TUNNEL,
                tech: Tech::EnhancedConstitutionL1,
                refund: 100,
            },
            [W, N, N, N],
        ),
        (
            SimEvent::ResearchCompleted {
                producer: TUNNEL,
                tech: Tech::ImprovedMetabolismL2,
            },
            [W, N, N, N],
        ),
    ]
}

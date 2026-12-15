//! The blight mark (`super::buffs`): on each poisoned object, buildings included, after its buffs' marks, seen by
//! every player who sees it; its timer for its owner alone (`systems/mechanics/blight.md > Poisoned`).

use bevy::prelude::*;
use sc_sim::{ObjectId, ObjectKind, PlayerId, TICKS_PER_SECOND};

use super::buffs::{BlightMark, blight_marks, blight_shape};
use crate::blight_view::tests::{STORAGE_TILE, TARGET_AT, found, landed};
use crate::fog::Sight;
use crate::shapes::ColorMesh;
use crate::tuning::ClientTuning;

const P1: PlayerId = PlayerId(1);
const P2: PlayerId = PlayerId(2);

/// The Militant and the Storage poisoned at the landing each show a mark right of their HP bars' places: with its
/// timer, the seconds each has left, for their owner; without, for player 2 while the fog doesn't apply; none for
/// player 2 with the fog, who sees neither. Each is drawn, its timer's bar under it.
#[test]
fn a_poisoned_object_shows_a_blight_mark_and_its_owner_its_timer() {
    let t = landed();
    let sim = t.sim();
    let tuning = ClientTuning::default();
    let militant_id = found(sim, ObjectKind::Militant, TARGET_AT);
    let storage_id = found(sim, ObjectKind::Storage, STORAGE_TILE.center());
    let poisoned: Vec<ObjectId> = (sim.objects()).filter(|o| o.blight.is_some()).map(|o| o.id).collect();
    assert_eq!(
        poisoned,
        [militant_id, storage_id],
        "the Militant and the Storage, poisoned"
    );
    let marks = |player, fogged| blight_marks(sim, &Sight::new(sim, player, fogged), 1.0, &tuning);
    let own = marks(P1, true);
    let seconds = |id| {
        let timer = sim.object(id).and_then(|o| o.blight).expect("poisoned");
        timer.ticks() / TICKS_PER_SECOND as f32
    };
    assert_eq!(
        own.iter().map(|mark| mark.seconds).collect::<Vec<_>>(),
        [Some(seconds(militant_id)), Some(seconds(storage_id))]
    );
    assert!(
        seconds(storage_id) > seconds(militant_id),
        "the Storage's footprint picked up more"
    );
    let militant = sim.object(militant_id).unwrap();
    let bar = super::hp_bar(sim.map(), militant, 1.0, (1.0, (None, None)), &tuning.look);
    assert!(
        own[0].center.x > bar.center.x + bar.width / 2.0,
        "right of its bar's place"
    );
    assert_eq!(own[0].center.y, bar.center.y);
    let unfogged = marks(P2, false);
    assert_eq!(
        unfogged,
        own.iter()
            .map(|&mark| BlightMark { seconds: None, ..mark })
            .collect::<Vec<_>>(),
        "no timer for player 2"
    );
    assert_eq!(marks(P2, true), [], "player 2 sees neither");
    let vertices = |mark| {
        let mut mesh = ColorMesh::triangles();
        blight_shape(&mut mesh, mark, 0.0);
        mesh.vertex_count()
    };
    assert!(vertices(own[0]) > vertices(unfogged[0]), "the timer's bar");
    assert!(vertices(unfogged[0]) > 0);
}

//! Saves and replays (`docs/architecture/replays-and-golden-hashes.md > Replays and golden hashes`): a game saved in the middle of its Warp
//! Ins goes on exactly as the running one, and so does its replay.

use super::*;

/// A game saved in the middle of its Warp Ins loads and goes on exactly as the running one; the replay of its
/// commands, through its file, ends in the same state.
#[test]
fn warp_ins_go_on_alike_after_a_save_and_in_a_replay() {
    let mut t = base().start();
    t.debug_at(1, fund(P1, 1000))
        .debug_at(1, fund(P2, 1000))
        .at(1, P1, construction(&[1], warp(RoboPortal)))
        .at(2, P1, construction(&[2], warp(BioPortal)))
        .at(3, P2, construction(&[4], warp(EgressNode)))
        .at(500, P1, construction(&[2], CancelTransform))
        .at(520, P1, construction(&[2], warp(EgressNode)))
        .at(1400, P1, train(&[1], Drone));
    t.run_until(400);
    let saved = serde_json::to_string(t.sim()).unwrap();
    let mut loaded: Sim = serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded.state_hash(), t.sim().state_hash());
    assert_eq!(transform(&t, 1).frames_done(), 400);
    while t.sim().tick() < 1600 {
        t.step();
        loaded.step(t.replay().inputs.last().unwrap());
        assert_eq!(loaded.state_hash(), t.sim().state_hash(), "tick {}", t.sim().tick());
    }
    assert_eq!(
        completions(&t),
        [(642, 4, EgressNode), (1159, 2, EgressNode), (1280, 1, RoboPortal)]
    );
    assert_eq!(cancellations(&t), [(500, 2, BioPortal, 112)]);
    let replay: Replay = serde_json::from_str(&serde_json::to_string(t.replay()).unwrap()).unwrap();
    assert_eq!(replay.run().state_hash(), t.sim().state_hash());
}

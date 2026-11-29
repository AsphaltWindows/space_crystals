use super::*;

/// The burrowed Transport is underground and the surfaced one isn't: Burrow leads underground, Surface back, and
/// only the latter is a Surface, by its two types or by the type it leads into.
#[test]
fn the_transports_surface_is_the_deploy_out_of_the_ground() {
    let (surfaced, burrowed) = (
        ObjectKind::SubterraneanTransport,
        ObjectKind::SubterraneanTransportBurrowed,
    );
    assert!(is_underground(burrowed) && !is_underground(surfaced));
    assert!(!is_underground(ObjectKind::Hideout), "a structure is no unit");
    assert!(surfaces(burrowed, surfaced) && !surfaces(surfaced, burrowed));
    assert!(surfaces_into(surfaced) && !surfaces_into(burrowed));
    let (battery, deployed) = (ObjectKind::LaserBattery, ObjectKind::LaserBatteryDeployed);
    assert!(!surfaces(deployed, battery) && !surfaces_into(battery) && !surfaces_into(deployed));
}

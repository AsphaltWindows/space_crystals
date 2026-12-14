//! Each one-off is refused without each building it needs and queueable with them; Urgency, Reserve Boosters and
//! Wide-Field Optics need nothing beyond their building (`factions/syndicate/structures/optics_lab.md > Research >
//! Level requirements`, `factions/syndicate/structures/chemical_plant.md > Research`).

use super::*;

/// `lab`'s `tech` with the `needs` standing: the others, finished, behind the lab.
fn with(lab: ObjectKind, tech: Tech, needs: &[ObjectKind]) -> Result<(), Reject> {
    let mut kinds = vec![lab];
    kinds.extend_from_slice(needs);
    validate(&game(&kinds, 3), lab, tech)
}

/// Each building of `needs` taken away in turn is refused, naming it; all standing, it is queueable.
fn needs(lab: ObjectKind, tech: Tech, needs: &[ObjectKind]) {
    assert_eq!(with(lab, tech, needs), Ok(()), "{tech:?} with {needs:?}");
    for (i, &missing) in needs.iter().enumerate() {
        let mut rest = needs.to_vec();
        rest.remove(i);
        assert_eq!(
            with(lab, tech, &rest),
            Err(Reject::Requires(missing)),
            "{tech:?} without {missing:?}"
        );
    }
}

#[test]
fn refract_and_high_density_batteries_want_a_vehicle_assembly() {
    for tech in [Tech::Refract, Tech::HighDensityBatteries] {
        needs(ObjectKind::OpticsLab, tech, &[ObjectKind::VehicleAssembly]);
    }
}

#[test]
fn precision_collimators_want_an_aerospace_assembly_and_an_orbital_command() {
    needs(
        ObjectKind::OpticsLab,
        Tech::PrecisionCollimators,
        &[ObjectKind::AerospaceAssembly, ObjectKind::OrbitalCommand],
    );
}

#[test]
fn pressurized_tanks_want_a_vehicle_assembly_and_a_vault() {
    needs(
        ObjectKind::ChemicalPlant,
        Tech::PressurizedTanks,
        &[ObjectKind::VehicleAssembly, ObjectKind::Vault],
    );
}

#[test]
fn concussive_charges_want_a_vault() {
    needs(ObjectKind::ChemicalPlant, Tech::ConcussiveCharges, &[ObjectKind::Vault]);
}

#[test]
fn urgency_reserve_boosters_and_wide_field_optics_want_only_their_building() {
    needs(ObjectKind::NullChamber, Tech::Urgency, &[]);
    needs(ObjectKind::OrbitalCommand, Tech::ReserveBoosters, &[]);
    needs(ObjectKind::OrbitalCommand, Tech::WideFieldOptics, &[]);
}

# 0621 — Optics Lab one-offs require the buildings behind their units

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/optics_lab.md > Research` (Refract, High-Density Batteries, Precision Collimators, Level requirements, Panel)

## What changed and why
The user: each one-off requires the buildings needed to produce the units it upgrades:
- **Refract**: a **Vehicle Assembly** (producer of the Assault Bike and Shadebringer).
- **High-Density Batteries**: what the Laser Battery needs: a **Vehicle Assembly** (producer) and an Optics Lab (its prerequisite; the researching building itself).
- **Precision Collimators**: what the Prism needs: an **Aerospace Assembly** (producer) and an **Orbital Command** (prerequisite).

## Implementation impact
- Replaces 0619's Tunnel-tier requirements for High-Density Batteries (Tier 2+) and Precision Collimators (Tier 3), and 0616's "Refract needs only the Optics Lab".
- The Laser Weapons line keeps its Tunnel tiers (0618).
- Required buildings count once finished, anywhere in the network; checked when queued only (core/tech_and_research.md).
- Buttons greyed with the reason (e.g. "Requires a Vehicle Assembly", "Requires an Orbital Command").

## Verification
- With an Optics Lab but no Vehicle Assembly: Refract and High-Density Batteries are greyed "Requires a Vehicle Assembly"; once one finishes, both can be queued.
- Precision Collimators stays greyed until both an Aerospace Assembly and an Orbital Command are finished.

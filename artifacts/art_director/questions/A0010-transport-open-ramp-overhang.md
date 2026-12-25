# A0010 — May the Transport's lowered ramp reach past its Silhouette while it unloads?

- **Date**: 2026-12-25T16:05:00Z
- **Blocking**: the Subterranean Transport's unload animation, a later stage. Its components and full model aren't blocked.
- **Docs**: `core/art_direction.md > Drawn Size` (vehicles fill their Silhouette; thin parts may overhang by up to 8 su; raised barrels are exempt); `factions/syndicate/units/subterranean_transport.md` (Look, Rear hatch, unloading); the approved concept and views (`artifacts/art_director/previews/subterranean_transport/`)

## Question
The Transport's rear door is a ramp hinged at the bottom of its rear face, as in the approved concept and views. Closed, it is the rear face. Lowered for unloading, it lies from the hinge to the ground behind the vehicle, so its far edge reaches **about 23 su past the Silhouette's rear edge**. Drawn Size allows thin parts 8 su. May the lowered ramp overhang, while the Transport unloads?

## Context
- **The model** (components round 2): the Silhouette is 128 × 88 su. The ramp is about 30 su tall closed, the rear face's height. Lowered, it reaches 23.4 su behind the rear edge. A second review measured it.
- **When it shows:** only during the unload animation, while infantry walk down it. The Transport stands still then.
- **The render side:** the Director's render tool sizes the sprite's canvas from the model. The lowered ramp is cut by about 15 px at facings 0 and 24 in round 2's test. That is a technical point for the Director once the design answers.
- **What collides:** nothing new. The ramp would be a drawing, like a raised barrel. Units walking out of it already appear behind the vehicle.

## Options
- a. **The lowered ramp may overhang while unloading** (the Art Director's recommendation): an exemption like the raised barrels', drawn under units that walk over it, colliding with nothing. It keeps the approved look.
- b. **The ramp stays within 8 su:** it folds in two (a hinged lower leaf), or the door becomes two side doors or a door that lifts. This changes the approved concept and views.
- c. **The Silhouette grows behind** to cover the lowered ramp while unloading. This affects collision and is a play change.

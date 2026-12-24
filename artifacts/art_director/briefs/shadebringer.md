# Brief: the Shadebringer

- **Design**: `factions/syndicate/units/shadebringer.md` (Look, UnitBase, Sludge, Cover, Refract), `systems/mechanics/energy_and_effects.md > Ground fields`.
- **Kind**: `Shadebringer`, the Syndicate's support vehicle: wheeled, **no attack and no turret**. It lays a sludge trail and a smoke wall behind it, and can turn invisible with Refract.
- **Method**: a Blender Python script built from primitives and modifiers, as the Raptor and Lancer are, using the shared stage (`art/stage.toml`) and finish kit (`art/kit/finish.py`).
- **Look**: the user approved concept SB3n on 2026-12-23 ("I like it !"), `previews/shadebringer/concept.jpg`. The orthographic views SBV were approved the same day ("Looks good"), `previews/shadebringer/views.jpg`. Originals are in `art/approved/shadebringer/`.
- **The user's look** (0920):
  - low to the ground and stealthy, **not like a regular truck**;
  - 2 wheels at the front and 4 at the back;
  - two large cylindrical chemical canisters on top behind the cab, **showing no level**;
  - an enclosed cab with no canopy, with small windows set into the body's skin.
- **Standing taste**: vehicles are edgy, not cartoony, with **no cartoony domes**. The glazed nose is built from flat window panes in a faceted frame, never a smooth bubble.

## Size and footprint
- **Silhouette**: 104 × 60 su (length × width), a rectangle (0926), drawn inside it.
- **Height**: low. Take it from the side views, measured against the 104 su length (about 30–34 su to the top of the spine panel), and report it.
- **Origin**: at the middle on the ground; front +X.

## Parts
One part, `body` (a vehicle: 32 facings). It is made of:
- **Hull**: a low dark gunmetal body whose lower edge sweeps up into the nose with no square slab under it (the user on SB3: "the square base sticking out underneath the dome cockpit seems weird"). An amber light strip runs along each side between the wheels.
- **Nose and cockpit**: an enclosed nose glazed with small, flat, dark-tinted panes in a frame of ribs, set into the skin. A player-colour fender panel sits on each side behind the front wheel.
- **Spine**: a raised spine between the canisters, topped by a long player-colour panel.
- **Canisters**: two large black cylinders lying along the body either side of the spine, with banded ends, pipes running to the spine, and amber marker lights at their rear ends. Plain: no gauge, no window, no level.
- **Wheels**: six. One pair under the nose, two pairs at the rear, with amber hubs.
- **Rear**: a spray bar across the rear with nozzles, and two vents, where the sludge and smoke leave (0920, 0923). There are amber marker lights at the rear corners.
- **Points**: none in the contract fit, since there is no turret and no muzzle. I'll propose a `trail` empty at the spray bar's middle to the Director as a request; until then build it as `_trail`, a joint the tool ignores.

## Materials
- `TeamColor`: the spine panel and the two fender panels. Use the Syndicate's team roughness.
- Fixed lights, the same for every player and lighting nothing:
  - the amber side strips;
  - the canisters' and the rear corners' marker lights;
  - the wheel hubs.
- **Finish**: dark gunmetal with the 4K finish (seams, bolts and panel lines of 0.5 su or more); black canisters with brighter metal bands; dark glass.

## Animations (later, after the model is approved)
| Animation | Notes |
|---|---|
| `idle` | Still. |
| `move` | The wheels turning. |
| `death` | The chemicals explode (0920; animation only). |

The trail effects (the sludge and the smoke) are drawn by the client, not by the model.

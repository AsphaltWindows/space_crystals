"""Components: the pieces a unit is assembled from, each built once and shared by every unit that has it (the user's
asset workflow, artifacts/art_director/insights.md > The asset workflow, 2026-12-18).

A component is a module with `build(sk, M, **options)`: it builds its meshes at the biped's rest pose (standing
straight, arms hanging: art/kit/biped.py), hangs each on its joint of the skeleton `sk` (`rig.Skeleton.attach`) and
returns them. `M` is the faction's materials. Front +X, the figure's left +Y, places in base su, as in every kit
model. A weapon component builds in its own frame instead and is placed in the hands by the unit (as
`legionnaire.rifle`).

Each component is matched to its approved views (front, back, both sides, top), reviewed twice (an Opus reviewer,
then a Fable one, in the live Blender) and then assembled into the units; `live.py` builds one in the live Blender
for that work.
"""

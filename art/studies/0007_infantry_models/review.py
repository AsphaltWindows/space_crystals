"""Study 0007: every faction's infantry modelled on the shared kit (art/kit/README.md), overnight 2026-12-17 (the
user: "I will go to sleep, but please proceed for all of our infantry"), shown as the game draws them
(art/tools/model_review.py): one review page per faction.

python3 art/studies/0007_infantry_models/review.py FACTION FINAL_DIR OUT.html [--legionnaire DIR] [--extra NAME=PNG]
  FINAL_DIR holds the render tool's output per unit (`<kind>/`, the Cults' looks `<kind>_<look>/`); the Colonists'
  page also takes the Legionnaire's renders (`--legionnaire`, holding sabre_legionnaire/ and rifle_legionnaire/).
  A unit whose folder is missing is left off the page and listed as not finished.
"""
import argparse
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ART, 'tools'))

from model_review import build  # noqa: E402

PREVIEWS = os.path.join(os.path.dirname(ART), 'artifacts', 'art_director', 'previews')
ROWS = ['east', 'east-south-east', 'south-east', 'south-south-east', 'south', 'south-south-west', 'south-west',
        'west-south-west', 'west', 'west-north-west', 'north-west', 'north-north-west', 'north', 'north-north-east',
        'north-east', 'east-north-east']
STRIDE = dict(cycle=0.5, pattern=[0.4, 0.1, 0.4, 0.1])     # systems/units.md > StrideMovement, the default stride
LOOKS = [('', 'Unaugmented', ''), ('constitution', 'Enhanced Constitution', '_constitution'),
         ('metabolism', 'Improved Metabolism', '_metabolism'), ('both', 'Both augmentations', '_both')]

# Per faction: (kind, label, concept stem under previews/, the concept's code, MaxSpeed su/s).
FACTIONS = {
    'gdo': dict(name='GDO', units=[
        ('peacekeeper', 'Peacekeeper', 'peacekeeper/concept', 'G7-O-PK3', 144),
        ('peacekeeper_shielded', 'Peacekeeper (Shielded)', 'peacekeeper/concept', 'G7-O-PK3, its shield raised', 72),
        ('rocketman', 'Rocketman', 'rocketman/concept', 'G7-N-RM7', 128),
        ('field_engineer', 'Field Engineer', 'field_engineer/concept', 'G3-P-FE', 144),
        ('drone_operator', 'Drone Operator', 'drone_operator/concept', 'G7-N-DO2', 144)]),
    'syndicate': dict(name='Syndicate', units=[
        ('guard', 'Guard', 'guard/concept', 'S6-C-GU13', 144),
        ('agent', 'Agent', 'agent/concept', 'S6-C-AG32', 192),
        ('grenadier', 'Grenadier', 'grenadier/concept', 'S6-C-GR187', 192)]),
    'cults': dict(name='Cults', units=[
        ('recruit', 'Recruit', 'recruit/concept', {'': 'C2-N-RE5', 'constitution': 'C3-P-RC', 'metabolism': 'C3-P-RM',
                                                    'both': 'C3-P-RB2'}, 144),
        ('militant', 'Militant', 'militant/concept', {'': 'C4-N-MI7', 'constitution': 'C5-N-MC7',
                                                       'metabolism': 'C5-N-MM17', 'both': 'C5-N-MB19'}, 144),
        ('gunner', 'Gunner', 'gunner/concept', {'': 'C4-N-GS', 'constitution': 'C5-N-GC', 'metabolism': 'C5-N-GM',
                                                 'both': 'C5-N-GB2'}, 128),
        ('disciple', 'Disciple', 'disciple/concept', {'': 'C6-N-DS4', 'constitution': 'C7-P-DC11',
                                                       'metabolism': 'C7-P-DM1', 'both': 'C7-N-DB'}, 144)]),
    'colonists': dict(name='Colonists', units=[
        ('sabre_legionnaire', 'Legionnaire (Sabre)', 'legionnaire/concept', 'L3-N-LC28', 176),
        ('rifle_legionnaire', 'Legionnaire (Rifle)', 'legionnaire/concept_rifle', 'L5-N-LG7', 176),
        ('missile_slinger', 'Slinger (Missile)', 'slinger/concept', 'L10-P-SM37', 176),
        ('rifle_slinger', 'Slinger (Rifle)', 'slinger/concept_rifle', 'L5-N-LG56', 176),
        ('psion', 'Psion', 'psion/concept', 'L3-N-PS22', 192)]),
}

# Filled from the modellers' reports and my own review: per faction the page's notes and ask, per kind its notes.
NOTES = {
    'colonists': [
        'One unit family, one kit: the Slinger wears the Legionnaire\'s armour and shares its skeleton and run (your '
        'rule: one unit family wears one kit). The Psion, the elite, has its own: dreadlocks under a forehead guard, '
        'layered arm guards, the long violet glaive. All five share the scale, the palette and the run of every '
        'infantry unit (<code>art/kit/biped.py</code>).',
        'Player colour on the shoulder domes and chest panels (the Psion: its arm guards), 11 to 19% of the '
        'Legionnaire depending on the facing, 6 to 21% of the Slinger, 4 to 16% of the Psion (about 6% from '
        'behind). The eyes stay pale blue and the weapons\' glows violet for every player.',
        'The models are lit more evenly than the paintings, whose shading is more dramatic. Matched in overall '
        'brightness, the legs come out a little lighter at game size and the heads a little darker. More contrast '
        'would be a change to the stage\'s light, for every model at once.',
        'Weapons point where the unit faces. From the south-east the rifles are foreshortened and their violet '
        'muzzles smaller than in the paintings, which held them across the picture.',
        'The run is 8 frames on the stride. The game\'s default stride is uneven (each half second: 40% of the '
        'distance, 10%, 40%, 10%), so each foot lands and stays planted through the slow quarter while the body '
        'passes over it: a run with a slight surge, as the game moves the unit.',
        'The game\'s player blue is brighter and more saturated than the concepts\' painted blue. That colour is the '
        'game\'s; if you want it softer, I\'ll ask the Director.',
        'Not made yet: attacks, deaths and the swaps between forms; the game doesn\'t draw them yet.',
    ],
}
ASKS = {
    'colonists': '<b>To answer:</b> can the Legionnaire\'s two forms go to the Director as the pipeline test\'s '
                 'infantry unit? And anything to change on the Slinger or the Psion?',
}
UNIT_NOTES = {
    'sabre_legionnaire': [
        'At game size my first armour came out a fifth brighter than the painting; the armour and the suit are '
        'darkened to match (the figure further down).'],
    'rifle_legionnaire': ['The same model as the sabre form, the gun at the shoulder and the sabre sheathed.'],
    'missile_slinger': [
        'The launcher rides the left shoulder, swung up in a plane turned 45° to its left, as both paintings show it.',
        'Its barrels\' tips glow violet at rest, as painted. Should they glow only when it fires? Your call.',
        'Three muzzle points, one per barrel: a salvo is three missiles.'],
    'rifle_slinger': [
        'The launcher stands upright behind the left shoulder and rises about 4 su above the helmet; nothing else '
        'rises past the shoulders. From the west and north-west its violet core shows behind the back.'],
    'psion': [
        'The glaive is held across the body, its butt out at the right hip, so that both hands reach it (the '
        'painting\'s line put the left hand out of reach). At the concept\'s facing the hands and the tip land '
        'within 1 to 2 px of the painting.',
        'The blade bends up so it stays long when the glaive points at the camera; its tip reaches the edge of the '
        'unit\'s circle, about 45 su high. The painting\'s soft halo can\'t be drawn by a hard-edged sprite: a glow '
        'effect would be the client\'s.',
        'The dreadlocks are rigid. Should they sway when it runs?'],
}
TEXT = {
    'colonists': dict(
        title='Colonist Infantry Models', h1='The Colonists\' infantry, modelled',
        lede='The Colonists\' infantry as 3D models: both forms of the Legionnaire, both forms of the Slinger, and the '
             'Psion, built in Blender from the concepts you chose and rendered by the Director\'s render tool. '
             'Everything here is drawn the way the game draws sprites: the player colour tinted in, the ground '
             'shadow, 16 facings, the standing pose and the run on the stride. Once you approve them, they go to '
             'the Director.'),
}


def unit(kind, label, stem, code, speed, folder, source=None, field=True, light=False):
    u = dict(key=kind, label=label, dir=folder, players=['blue', 'red'], speed=speed, **STRIDE,
             concept=os.path.join(PREVIEWS, stem + '.jpg'), concept_tile=os.path.join(PREVIEWS, stem + '_64px.png'),
             concept_code=code, concept_row=2, run_rows=[0, 2, 4, 12], row_names=ROWS, field=field,
             notes=UNIT_NOTES.get(os.path.basename(folder), ()))
    if source:
        u['source'] = source
    if light:      # a look beside its unit: one player's facings, two run facings
        u.update(facing_players=['blue'], run_rows=[2, 8])
    return u


def page(faction, final, legionnaire=None, extras=()):
    f = FACTIONS[faction]
    units, missing = [], []
    for kind, label, stem, code, speed in f['units']:
        looks = LOOKS if isinstance(code, dict) else [('', '', '')]
        for look, look_label, suffix in looks:
            name = f'{kind}_{look}' if look else kind
            base = legionnaire if (legionnaire and kind.endswith('_legionnaire')) else final
            folder = os.path.join(base, name)
            if not os.path.exists(os.path.join(folder, 'sprite.json')):
                missing.append(f'{label}{", " + look_label if look else ""}')
                continue
            units.append(unit(kind, f'{label}{", " + look_label if look else ""}', stem + suffix,
                              code[look] if isinstance(code, dict) else code, speed, folder,
                              source=f'art/variants/{kind}/{look}' if look else None,
                              field=not look, light=bool(look)))
    notes = list(NOTES.get(faction, ()))
    if missing:
        notes.append('Not finished tonight: ' + ', '.join(missing) + '.')
    t = TEXT.get(faction, {})
    return dict(
        title=t.get('title', f'{f["name"]} Infantry Models'), eyebrow='Space Crystals · Art · Models',
        h1=t.get('h1', f'The {f["name"]}\'s infantry, modelled'),
        lede=t.get('lede', f'The {f["name"]}\'s infantry as 3D models, built in Blender from the concepts you chose '
                           'and rendered by the Director\'s render tool, drawn the way the game draws sprites: the '
                           'player colour tinted in, the ground shadow, 16 facings, the standing pose and the run on '
                           'the stride. Once you approve them, they go to the Director.'),
        units=units, notes=notes, ask=ASKS.get(faction, '<b>To answer:</b> which of these are ready for the '
                                                         'Director, and what would you change?'),
        extras=list(extras))


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('faction', choices=sorted(FACTIONS))
    ap.add_argument('final')
    ap.add_argument('out')
    ap.add_argument('--legionnaire')
    ap.add_argument('--armour', help='the Legionnaire\'s armour-brightness figure (study 0006)')
    a = ap.parse_args()
    extras = []
    if a.armour:
        extras.append(dict(title='The Legionnaire\'s armour brightness', image=a.armour,
                           text='At game size my first armour came out a fifth brighter than the paintings, though it '
                                'looked right enlarged. I darkened the armour and the suit until the numbers matched; '
                                'the Slinger wears the same.',
                           caption='Facing south-east on dirt, 64 px enlarged 4×: the concept, my first model, the '
                                   'darkened one (used). Top the sabre form, below the rifle form.'))
    print(build(page(a.faction, a.final, a.legionnaire, extras), a.out))

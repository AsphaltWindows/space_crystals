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
        ('slinger_missile', 'Slinger (Missile)', 'slinger/concept', 'L10-P-SM37', 176),
        ('slinger_rifle', 'Slinger (Rifle)', 'slinger/concept_rifle', 'L5-N-LG56', 176),
        ('psion', 'Psion', 'psion/concept', 'L3-N-PS22', 192)]),
}

# Filled from the modellers' reports and my own review: per faction the page's notes and ask, per kind its notes.
NOTES = {
    'cults': [
        'A fidelity pass, as you asked: each of the sixteen models set beside its painting at the painting\'s own '
        'scale and reworked part by part. Under each: the painting, last night\'s model and the model now at that '
        'scale, then the same at game size. The plain looks stand on the ground at the top; each augmented look '
        'follows its unit, in one player\'s colours.',
        'What changed in all of them: a face under the wrap (brow, eye sockets, nose, cheekbones, stubble) and a '
        'neck; shirt sleeves under the sleeveless tunic with a ragged armhole; cloth-wrapped forearms and hands with '
        'fingers (claws with Metabolism); baggy trousers with folds, a rip and a flat ragged patch; one wide sash '
        'with a knot and hanging ends. The Gunner wears its bandolier of big rounds; the Disciple a rounded hood and '
        'a long ragged shawl.',
        'Not there yet, and first on the next round\'s list: the head wraps stand much too tall and push the faces '
        'down and small, where the paintings wear a snug wrap over a big weathered face; the Disciple\'s hood is a '
        'stiff tall cone where the painting drapes a soft hood with the face lit inside; the tunics hang to the knee '
        'where the paintings\' stop at the upper thigh.',
        'Player colour on the cloth, as settled: the wrap, the scarf, the sash, the trouser patch, the Disciple\'s '
        'hood and shawl. The game\'s player blue is brighter than the paintings\' navy; it shows most on the '
        'Disciple.',
        'Each run is drawn at the unit\'s base speed (the Recruit, the Militant and the Disciple 144 su/s, the Gunner '
        '128); Improved Metabolism plays the same steps faster, so the feet stay planted at every research level.',
        'Only the plain looks can go to the Director for now: the game draws one sprite per kind, and I\'ve asked the '
        'Director for looks (request 0003). A second critical round on every unit is under way, as you asked. Not '
        'made yet: attacks, deaths and the Disciple\'s illusions.',
    ],
    'syndicate': [
        'Two critical rounds against the paintings, as you asked. Under each unit, at the painting\'s own scale: the '
        'painting, last night\'s model, the model after the first round, and now; then the same at game size.',
        'The second round, common to all three: the leaf springs are flat steel bars bent into the canon "[" (your '
        'saved leg sheet), no longer round tubes in half-circles; fuller cargo trousers and chunky laced boots '
        'strapped to the footplates, the boots sitting lower over a shorter post, as in every painting and the leg '
        'sheet (the hips, knees and pads stay where the canon puts them); smaller heads sized to each painting, on '
        'a short neck, with the rounded respirator and its filter showing; the free arm hanging straight; the legs '
        'a little further apart.',
        'The first round: the blue only on the jumpsuit\'s shoulders, upper arms and upper chest; the webbing vest '
        'and harness (the Guard: its armour plate); the bigger upper body; the helmets, goggles and packs; and the '
        'three changes you asked for to the Guard\'s laser and the Grenadier\'s launcher.',
        'Not copied from the paintings, on purpose: they turn each chest toward the viewer and draw the legs almost '
        'side-on. One model seen from the game\'s angle can\'t do both, and a turned chest would show from all 16 '
        'facings; so the torsos stay square, and the springs\' top arms rise a little from the knee where the '
        'paintings draw them level.',
        'Each run is drawn for the unit\'s speed in the design (the Guard 144 su/s, the Agent and the Grenadier 192). '
        'The hands stay on what they hold, and nothing passes through the legs in any frame (checked part by part).',
        'Not made yet: attacks and deaths; the game doesn\'t draw them yet.',
    ],
    'gdo': [
        'A fidelity pass, as you asked: each model set beside its painting at the painting\'s own scale and reworked '
        'part by part. Under each unit: the painting, last night\'s model and the model now at that scale, then the '
        'same at game size.',
        'The paintings drew the GDO soldiers about a third taller than the 35 su every infantry unit stands. The '
        'models keep 35 su and take the paintings\' proportions, so beside them the painting looks bigger.',
        'What changed: armoured bodies with plates and seams instead of mannequins; the faces show under the '
        'Rocketman\'s, the Field Engineer\'s and the Drone Operator\'s helmets; the gear placed from the paintings: '
        'the carbine level at the chest and the shield on the left forearm, the launcher\'s two blue bands, the '
        'toolbox\'s blue lid on the shoulder with two gas bottles and a lit torch, the drone\'s rack with four rotor '
        'rings.',
        'Player colour as trims and pads, as you asked of the concepts: the pauldrons\' rims, the shield\'s rim and '
        'stripe, the launcher\'s bands, the toolbox lid, the vest stripes and piping, the shoulder pads.',
        'Still too dark: to match the concepts\' darker game-size tiles, this pass took the clothes and the '
        'Peacekeeper\'s plates below the paintings\' values. The next round brings them back to the painted values; '
        'the concept tiles stand on darker ground than the game\'s, which is what skewed the numbers.',
        'Each run is drawn for the unit\'s speed (the Peacekeeper 144 su/s, 72 with the shield up, the Rocketman 128). '
        'The Field Engineer and the Drone Operator are drawn at 144 until the Designer answers A0005.',
        'A second critical round on every unit is under way, as you asked; this page shows where the first one '
        'ended. Not made yet: attacks, deaths, and the shield\'s raise and lower.',
    ],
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
    'cults': '<b>To answer:</b> what else departs from the paintings? And the Disciple\'s hood: keep the game\'s '
             'bright player colour, or ask the Director for a darker shade of it for cloth, as painted?',
    'syndicate': '<b>To answer:</b> what else departs from the paintings? And the Grenadier\'s shells: dull bronze, '
                 'as painted, or steel, as the style guide\'s "no brass" would have it?',
    'gdo': '<b>To answer:</b> what else departs from the paintings? And the Field Engineer: no shoulder pads, as in the '
           'painting you chose, or the blue pads the style guide gives all four GDO units?',
    'colonists': '<b>To answer:</b> can the Legionnaire\'s two forms go to the Director as the pipeline test\'s '
                 'infantry unit? And anything to change on the Slinger or the Psion?',
}
UNIT_NOTES = {
    'recruit_metabolism': [
        'The low crouch, the glowing veins and eyes, and the bandana\'s two long tails streaming out behind.'],
    'militant': [
        'The rifle, its low hold and both hands as you chose them; the rifle\'s old wood stays orange-brown.'],
    'gunner': [
        'The long rifle over the right shoulder, rising above the head in every facing, as painted; thirteen big '
        'rounds on a leather strap across the chest and eight more over the sash. Its bipod comes with the attack.'],
    'disciple': [
        'The hood and shawl in full player colour where the painting shades them navy; a darker shade for cloth would '
        'need a change to how the game tints player colour, which is yours to decide. The glowing eyes are modelled '
        'the size they are painted, so they show at game size.'],
    'disciple_constitution': [
        'The long shawl in every look, as decided, the crystal-studded arms bare below it.'],
    'guard': [
        'The laser, back to front as painted: the receiver with its amber cells, seven flat soft-edged fins, a plain '
        'block, a ribbed collar and the big round red lens; under the fins a thinner, pinker red tube with metal end '
        'caps, and the dark rail with its small lug under it. Two ribbed hoses loop from the pack to its rear.',
        'The chest plate in two faceted parts, a ridged upper plate over a separate belly plate, as painted.'],
    'agent': [
        'The pick, as painted: a dark-steel haft with a bright edge over the right shoulder, gripped by a big fist at '
        'the chest; its head swept back so the upper point stands beside the helmet; the amber hub a short glowing '
        'cylinder in the head\'s dark metal (no flat disc). The pistol\'s grip stands up out of the thigh holster.',
        'Its <code>muzzle</code> point stands where the pistol will be clipped onto the forearm to fire.'],
    'grenadier': [
        'The launcher on the mount we agreed, proportioned to the painting: the sleeve runs almost to the muzzle, the '
        'squared housing carries the amber light mid-gun, the muzzle is a short narrow stub with a dark bore. Turned '
        '20° inward so the parts land where the painting puts them; still tilted 20° at rest. A bigger amber cell on '
        'the pack, as painted.',
        'Five shells on a strap across the chest in dull bronze, as painted, without the brief\'s amber caps: they '
        'are ammunition, not lights. The style guide rules out brass for the Syndicate; say if you want them steel.'],
    'peacekeeper': [
        'The carbine, a third longer than painted as decided, held level at the chest; the shield on the left '
        'forearm, its outer edge turned back, as painted. The plates came out darker than the painting\'s gunmetal: '
        'the next round restores them.'],
    'peacekeeper_shielded': [
        'No painting shows the shield up, so this pose is mine: the same shield raised in front, the carbine lowered '
        'along the right thigh. No muzzle point: it cannot attack.'],
    'rocketman': [
        'The face shows now, under a smaller helmet with the blue goggles; the launcher olive-grey with two wide blue '
        'bands, a flared rear and a muzzle ring; two spare rockets behind the head. Next round: the muzzle open with '
        'its bore showing, as painted, and lighter fatigues.'],
    'field_engineer': [
        'The toolbox, a blue lid over a deep dark body, on the left shoulder, held at its far end; the hard hat with '
        'its lamp and ear defenders; two gas bottles and a hose to the lit torch. The lamp and the flame glow the '
        'same for every player.',
        'No shoulder pads, as in the painting you chose, though the style guide gives blue pads to all four GDO '
        'units.'],
    'drone_operator': [
        'The drone\'s rack: grey rails, the drone body upright behind the head, four rotor rings, two at head height '
        'and two by the hip; the grey vest outlined in player-colour piping; the controller in both hands. Next '
        'round: slimmer legs and lighter fatigues, as painted.'],
    'sabre_legionnaire': [
        'At game size my first armour came out a fifth brighter than the painting; the armour and the suit are '
        'darkened to match (the figure further down).'],
    'rifle_legionnaire': ['The same model as the sabre form, the gun at the shoulder and the sabre sheathed.'],
    'slinger_missile': [
        'The launcher rides the left shoulder, swung up in a plane turned 45° to its left, as both paintings show it.',
        'Its barrels\' tips glow violet at rest, as painted. Should they glow only when it fires? Your call.',
        'Three muzzle points, one per barrel: a salvo is three missiles.'],
    'slinger_rifle': [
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
    'gdo': dict(
        title='GDO Infantry Models', h1='The GDO\'s infantry, closer to the paintings',
        lede='The Peacekeeper, the Rocketman, the Field Engineer and the Drone Operator after a pass for fidelity to '
             'the paintings you chose: each model set beside its painting at the painting\'s own scale and reworked '
             'part by part, then rendered by the Director\'s render tool the way the game draws sprites: the player '
             'colour tinted in, the ground shadow, 16 facings, the standing pose and the run on the stride. Last '
             'night\'s model stands beside each, so you can see what changed.'),
    'syndicate': dict(
        title='Syndicate Infantry Models', h1='The Syndicate\'s infantry, closer to the paintings',
        lede='The Guard, the Agent and the Grenadier after a pass for fidelity to the paintings you chose: each model '
             'set beside its painting at the painting\'s own scale and reworked part by part, then rendered by the '
             'Director\'s render tool the way the game draws sprites: the player colour tinted in, the ground '
             'shadow, 16 facings, the standing pose and the run on the stride. Last night\'s model stands beside '
             'each, so you can see what changed.'),
    'cults': dict(
        title='Cults Infantry Models', h1='The Cults\' infantry, closer to the paintings',
        lede='The Recruit, the Militant, the Gunner and the Disciple, each plain and in its three augmented looks, '
             'after a pass for fidelity to the paintings you chose: each model set beside its painting at the '
             'painting\'s own scale and reworked part by part, then rendered by the Director\'s render tool the way '
             'the game draws sprites: the player colour tinted in, the ground shadow, 16 facings, the standing pose '
             'and the run on the stride. Last night\'s model stands beside each, so you can see what changed.'),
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


CROP_Y = {'colonists': 0, 'syndicate': 0, 'cults': 0, 'gdo': 44}   # close-up crop (top) per faction, 320 x 384


def page(faction, final, legionnaire=None, extras=(), before=None, before_legionnaire=None, cu_before=None,
         cu_after=None, cu_mid=None):
    """`before` (and `before_legionnaire`): the overnight renders, shown beside the new ones; `cu_before`/`cu_after`:
    close-ups at the painting's scale (fid/cu_aligned.sh), named <kind> or <kind>_<look>."""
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
            u = unit(kind, f'{label}{", " + look_label if look else ""}', stem + suffix,
                     code[look] if isinstance(code, dict) else code, speed, folder,
                     source=f'art/variants/{kind}/{look}' if look else None, field=not look, light=bool(look))
            bbase = before_legionnaire if (before_legionnaire and kind.endswith('_legionnaire')) else before
            if bbase and os.path.exists(os.path.join(bbase, name, 'sprite.json')):
                u.update(before=os.path.join(bbase, name),
                         before_caption='Before (last night\'s model), as the game draws it, enlarged 4×',
                         model_caption='Now, as the game draws it, enlarged 4×')
            if cu_before and cu_after and os.path.exists(os.path.join(cu_after, name + '.png')):
                y = CROP_Y[faction]
                box = (96, y, 416, y + 384)
                u['closeups'] = [
                    dict(image=os.path.join(PREVIEWS, stem + suffix + '.jpg'), crop=box,
                         caption=f'The concept, {u["concept_code"]}, at its own scale'),
                    dict(image=os.path.join(cu_before, name + '.png'), crop=box,
                         caption='Before: last night\'s model, same camera, facing and scale')]
                if cu_mid and os.path.exists(os.path.join(cu_mid, name + '.png')):
                    u['closeups'].append(dict(image=os.path.join(cu_mid, name + '.png'), crop=box,
                                              caption='After the first critical round'))
                u['closeups'].append(dict(image=os.path.join(cu_after, name + '.png'), crop=box,
                                          caption='Now: after the second critical round' if cu_mid else
                                          'Now: the model after the fidelity pass'))
            units.append(u)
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
    ap.add_argument('--before', help='the overnight renders (one folder per kind), shown beside the new ones')
    ap.add_argument('--before-legionnaire', help='the overnight Legionnaire renders')
    ap.add_argument('--cu-before', help='close-ups of the overnight models at the painting\'s scale')
    ap.add_argument('--cu-after', help='close-ups of the new models at the painting\'s scale')
    ap.add_argument('--cu-mid', help='close-ups of an earlier round, shown between before and after')
    a = ap.parse_args()
    extras = []
    if a.armour:
        extras.append(dict(title='The Legionnaire\'s armour brightness', image=a.armour,
                           text='At game size my first armour came out a fifth brighter than the paintings, though it '
                                'looked right enlarged. I darkened the armour and the suit until the numbers matched; '
                                'the Slinger wears the same.',
                           caption='Facing south-east on dirt, 64 px enlarged 4×: the concept, my first model, the '
                                   'darkened one (used). Top the sabre form, below the rifle form.'))
    print(build(page(a.faction, a.final, a.legionnaire, extras, a.before, a.before_legionnaire, a.cu_before,
                     a.cu_after, a.cu_mid), a.out))

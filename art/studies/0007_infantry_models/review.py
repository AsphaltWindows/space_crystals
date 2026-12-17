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
        'Two critical rounds against the paintings, as you asked. Under each unit, at the painting\'s own scale: the '
        'painting, last night\'s model, the model after the first round (on this page this morning), and now; then '
        'the same at game size. The plain looks stand on the ground at the top; each augmented look follows its '
        'unit, in one player\'s colours.',
        'When comparing: the paintings stand their figures about two game pixels higher in the frame than the models, '
        'and a little taller, so the models\' heads look a touch low beside them.',
        'The second round: the head wraps snug to the skull, the faces bigger and higher under them, with hollow '
        'cheeks, a moustache and stubble; thinner, softer scarf rolls; the Disciple\'s hood rebuilt as draped cloth '
        'over a lit face with glowing eyes; the tunics shorter, to mid-thigh, ragged and greyer; the bandana\'s '
        'tails two separate ribbons; the crystals sharper prisms with glowing aqua edges; in the run, the free arm no '
        'longer swings up behind the head.',
        'The first round: faces and necks, shirt sleeves, wrapped forearms and hands with fingers (claws with '
        'Metabolism); baggy trousers with folds, a rip and a patch; one wide sash with a knot; the Gunner\'s '
        'bandolier.',
        '<b>Not there yet</b>, and next: the Disciple\'s shawl hangs to the sash, where the paintings stop it at '
        'mid-chest (a short capelet to the upper chest in the Constitution and Both looks); the bandana\'s tails came '
        'out too thin to show at game size; the Constitution crystals are smaller than painted; crouched, the near '
        'side of the Disciple\'s hood still hides part of his face.',
        'Player colour on the cloth, as settled: the wrap, the scarf, the sash, the trouser patch, the Disciple\'s '
        'hood and shawl. The game\'s player blue is brighter than the paintings\' navy; it shows most on the '
        'Disciple.',
        'Each run is drawn at the unit\'s base speed (the Recruit, the Militant and the Disciple 144 su/s, the Gunner '
        '128); Improved Metabolism plays the same steps faster, so the feet stay planted at every research level.',
        'Only the plain looks can go to the Director for now: the game draws one sprite per kind, and I\'ve asked the '
        'Director for looks (request 0003). Not made yet: attacks, deaths and the Disciple\'s illusions.',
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
        'Three critical rounds against the paintings, as you asked. Under each unit, at the painting\'s own scale: '
        'the painting, last night\'s model, the model after the second round (on this page an hour ago), and now; '
        'then the same at game size.',
        'The paintings drew the GDO soldiers about a third taller than the 35 su every infantry unit stands. The '
        'models keep 35 su and take the paintings\' proportions, so beside them the painting looks bigger.',
        'The second round: the clothes and the Peacekeeper\'s gunmetal back at the painted values (the first round '
        'had taken them darker, chasing the concepts\' game-size tiles, which stand on darker ground); fitted '
        'trousers with cargo pockets, bloused or cuffed over new boots: laced for the Rocketman and the Drone '
        'Operator, pull-on for the Field Engineer, armoured for the Peacekeeper; the stance as painted.',
        'The first round: armoured bodies with plates and seams instead of mannequins; the faces under the '
        'Rocketman\'s, the Field Engineer\'s and the Drone Operator\'s helmets; the gear placed from the paintings.',
        'Player colour as trims and pads, as you asked of the concepts: the pauldrons\' rims, the shield\'s rim and '
        'stripe, the launcher\'s bands, the toolbox lid, the vest stripes and piping, the shoulder pads.',
        'The third round: the fine cloth creases gone (they read as crumpled paper here and didn\'t show at game '
        'size); no knee pads on the Rocketman and the Field Engineer, as painted; the Rocketman\'s far shoulder pad '
        'blue and his two spare rocket tips behind the helmet; the Field Engineer\'s torch a steel tube with a brass '
        'valve and nozzle, his gloves darker leather, his hat a greyer olive; no white glint on the Peacekeeper\'s '
        'forearm.',
        'Each run is drawn for the unit\'s speed (the Peacekeeper 144 su/s, 72 with the shield up, the Rocketman 128). '
        'The Field Engineer and the Drone Operator are drawn at 144 until the Designer answers A0005. Not made yet: '
        'attacks, deaths, and the shield\'s raise and lower.',
    ],
    'colonists': [
        'Three critical rounds against the paintings, as you asked. Under each unit, at the painting\'s own scale: '
        'the painting, last night\'s model, the model after the second round (on this page earlier today), and now; '
        'then the same at game size.',
        'The third round, on the Legionnaire\'s kit (the Slinger wears it too): the helmet rebuilt as the paintings '
        'draw it, a pale skull with a dark eye cavity under a pearl brow, two glowing eyes in it, and a pale mandible '
        'down to a chin point; the rifle in its painted parts, back to front: the receiver with its stock, the pistol '
        'grip and trigger guard, a step down to a slimmer shroud, the ribbed foregrip with the left hand on it, and a '
        'muzzle collar with a glowing core; the same rifle slimmer at the hip, hanging clear of the leg as it runs; '
        'the feet back to the painted size.',
        'The Psion, rebuilt from the shoulders up: a close cap of beaded cornrows, the cream diadem on the brow, the '
        'face in full view with two large glowing eyes, thin locks beside and behind it to the upper chest and the '
        'shoulder blades (the backplate\'s blue V shows from behind); the guards built as a domed top tier and three '
        'curved, flaring plates with dark steps and lacing, and the hip plates the same way.',
        'The second round: slim dark suit limbs under separate bevelled pearl plates, a near-white pearl, a slim '
        'tapering tail, the dark throat the paintings show.',
        '<b>Not there yet</b>: the Psion\'s top guard plate should be blue, as painted, where ours puts a pearl cap '
        'over the blue band; his blade is whiter than the painting\'s violet. At game size the rifle forms come out '
        'a little brighter than their paintings (the sabre form matches its own); the paintings set the rifle forms '
        'in a darker light.',
        'Player colour on the shoulder domes and the chest panel; on the Psion, his guards\' bands, the chest V, the '
        'belly and the back. The eyes stay pale blue and the weapons\' glows violet for every player. The run is 8 '
        'frames on the stride. Not made yet: attacks, deaths and the swaps between forms.',
    ],
}
ASKS = {
    'cults': '<b>To answer:</b> what else departs from the paintings? And the Disciple\'s hood: keep the game\'s '
             'bright player colour, or ask the Director for a darker shade of it for cloth, as painted?',
    'syndicate': '<b>To answer:</b> what else departs from the paintings? And the Grenadier\'s shells: dull bronze, '
                 'as painted, or steel, as the style guide\'s "no brass" would have it?',
    'gdo': '<b>To answer:</b> what else departs from the paintings? And the Field Engineer: no shoulder pads, as in the '
           'painting you chose, or the blue pads the style guide gives all four GDO units?',
    'colonists': '<b>To answer:</b> what else departs from the paintings, beyond what the third round is already '
                 'fixing?',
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
        'The hood and shawl in every look (one painting had shrunk the shawl to a scarf); the next round shortens it '
        'to the capelet this painting shows, the crystal-studded arms bare below it.'],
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
        'The carbine as painted (your longer pick), held across the chest; the shield on the left forearm, its outer '
        'edge turned back, as painted. Gunmetal plates at the painted value over dark seams; arm plates, bracers '
        'and elbow pads give the arms the painting\'s bulk.',
        'In the run the shield rides higher and a little forward, so the knees pass behind it instead of through '
        'it; at rest it hangs as painted.'],
    'peacekeeper_shielded': [
        'No painting shows the shield up, so this pose is mine: the same shield raised in front, the carbine lowered '
        'along the right thigh. No muzzle point: it cannot attack.'],
    'rocketman': [
        'The launcher lowered a little onto the shoulder, as painted, its muzzle open: a thick dark ring, a lighter '
        'lip and the dark bore; the right elbow tucked under the pad; olive-khaki webbing over charcoal fatigues, '
        'the side pouch behind the elbow.',
        'His far shoulder pad blue, as painted, a little bigger than the painting\'s so it covers the raised shoulder; '
        'two spare rockets behind the helmet. The near pad is still a dome, mostly behind the launcher, where the '
        'painting has a flatter shield-shaped pad. The painted tube is a little thicker in the middle; ours keeps its '
        'thickness so the hands stay on the grips.'],
    'field_engineer': [
        'The toolbox a little bigger and lower, behind the head, with a label on its front; two broader blue bands '
        'on the vest; the torch at his side with the arm hanging, as painted: a steel tube with a brass valve, bent '
        'down at the nozzle, the flame where the painting puts it; the hat\'s brim shorter and the chin '
        'up, so the nose and mouth show. From the game\'s steeper camera the eyes stay under the brim.',
        'No shoulder pads, as in the painting you chose, though the style guide gives blue pads to all four GDO '
        'units.'],
    'drone_operator': [
        'Slimmer, as painted: the arms and legs thinner, knee pads, cargo pockets and laced boots. The drone\'s rack, '
        'the vest\'s plates and piping and the controller in both hands are as before.',
        'The painting turns her a little more toward the viewer; the model faces the same way as every unit here.'],
    'sabre_legionnaire': [
        'The sabre held low across the body and the rifle hanging at the right hip, as painted. This painting sets '
        'the Colonists\' brightness, and at game size the model now comes close to it at every level.'],
    'rifle_legionnaire': [
        'The same model as the sabre form, the rifle in both hands and the sabre sheathed. The rifle points where '
        'the unit faces, a little low; the painting aims it across the picture. No magazine, as painted.'],
    'slinger_missile': [
        'The launcher rides the left shoulder, swung up in a plane turned 45° to its left, as both paintings show it.',
        'Its barrels\' tips glow violet at rest, as painted. Should they glow only when it fires? Your call.',
        'Three muzzle points, one per barrel: a salvo is three missiles.'],
    'slinger_rifle': [
        'The launcher stands upright behind the left shoulder and rises about 4 su above the helmet; nothing else '
        'rises past the shoulders. From the west and north-west its violet core shows behind the back.'],
    'psion': [
        'The glaive is held across the body, its butt out at the right hip, so that both hands reach it. Its blade '
        'bends up so it stays long when the glaive points at the camera; the painting\'s soft halo can\'t be drawn '
        'by a hard-edged sprite: a glow effect would be the client\'s.',
        'His plates have a satin finish, softer than the Legionnaire\'s gloss up close; the pearl is the same.',
    'The dreadlocks are rigid. Should they sway when it runs?'],
}
TEXT = {
    'gdo': dict(
        title='GDO Infantry Models', h1='The GDO\'s infantry, closer to the paintings',
        lede='The Peacekeeper, the Rocketman, the Field Engineer and the Drone Operator after three critical rounds '
             'against the paintings you chose: each model set beside its painting at the painting\'s own scale and '
             'reworked part by part, then rendered by the Director\'s render tool the way the game draws sprites: the player '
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
             'after two critical rounds against the paintings you chose: each model set beside its painting at the '
             'painting\'s own scale and reworked part by part, then rendered by the Director\'s render tool the way '
             'the game draws sprites: the player colour tinted in, the ground shadow, 16 facings, the standing pose '
             'and the run on the stride. Last night\'s model stands beside each, so you can see what changed.'),
    'colonists': dict(
        title='Colonist Infantry Models', h1='The Colonists\' infantry, closer to the paintings',
        lede='Both forms of the Legionnaire, both forms of the Slinger, and the Psion, after three critical rounds '
             'against the paintings you chose: each model set beside its painting at the painting\'s own scale and '
             'reworked part by part, then rendered by the Director\'s render tool the way the game draws sprites: '
             'the player colour tinted in, the ground shadow, 16 facings, the standing pose and the run on the '
             'stride. Last night\'s model stands beside each, so you can see what changed.'),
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


CU_LABELS = ['After the first critical round', 'Now: after the second critical round']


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
                                              caption=CU_LABELS[0]))
                u['closeups'].append(dict(image=os.path.join(cu_after, name + '.png'), crop=box,
                                          caption=CU_LABELS[1] if cu_mid else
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
    ap.add_argument('--cu-labels', nargs=2, metavar=('MID', 'NOW'), help='captions of the mid and now close-ups')
    a = ap.parse_args()
    extras = []
    if a.armour:
        extras.append(dict(title='The Legionnaire\'s armour brightness', image=a.armour,
                           text='At game size my first armour came out a fifth brighter than the paintings, though it '
                                'looked right enlarged. I darkened the armour and the suit until the numbers matched; '
                                'the Slinger wears the same.',
                           caption='Facing south-east on dirt, 64 px enlarged 4×: the concept, my first model, the '
                                   'darkened one (used). Top the sabre form, below the rifle form.'))
    if a.cu_labels:
        CU_LABELS[:] = a.cu_labels
    print(build(page(a.faction, a.final, a.legionnaire, extras, a.before, a.before_legionnaire, a.cu_before,
                     a.cu_after, a.cu_mid), a.out))

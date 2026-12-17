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
        'Sixteen models: each unit plain and with Enhanced Constitution, Improved Metabolism and both, one look each '
        'from one script (<code>art/kit/cults.py</code>). The plain looks stand on the ground at the top; each '
        'augmented look follows its unit, in one player\'s colours.',
        'One cloth tone per look across the four units, not each painting\'s own exposure, so a squad reads as one '
        'faction. Brightness matches the paintings at game size within the spread between the paintings themselves.',
        'Player colour on the cloth, as settled: the head wrap, the scarf, the sash, the trouser patch, and the '
        'Disciple\'s hood and shawl. The game\'s player blue is brighter than the paintings\' navy; it shows most on '
        'the Disciple, whose hood and shawl are half the figure.',
        'The crystals take the paintings\' pale aqua, not the game\'s placeholder cyan. The crystals\' colour is still '
        'open, to be settled with the crystal patch\'s look; it is one constant in the script.',
        'Each run is drawn at the unit\'s base speed (the Recruit, the Militant and the Disciple 144 su/s, the Gunner '
        '128). Improved Metabolism plays the same steps faster (the design\'s stride rule), so the feet stay planted '
        'at every research level.',
        'Only the plain looks can go to the Director now: the game draws one sprite per kind, and I\'ve asked the '
        'Director for looks (request 0003). The augmented looks\' sources wait in <code>art/variants/</code>.',
        'Not made yet: attacks (the Gunner\'s bipod among them), deaths and the Disciple\'s illusions; the game '
        'doesn\'t draw them yet.',
    ],
    'syndicate': [
        'Three models on the shared kit with the Syndicate\'s own legs (<code>art/kit/syndicate.py</code>): the canon '
        'stilts you saved, hips at 25 su and knees at 17, each pad straight under its knee, never flat-footed. The '
        'run is the shared one fitted to these legs, the pads kept level.',
        'Player colour on the chest and the shoulder, 10 to 12% of the figure; the eyes glow green for every player; '
        'the Guard alone wears the chest plate.',
        'The paintings\' upper bodies are about a fifth bigger than the block-outs they were painted over. The models '
        'keep the block-outs\' proportions, the design\'s size, so they read a little slimmer than the paintings.',
        'Brightness matched to the concepts at game size within a few points. The amber lights and the eyes are small '
        'fixed lights: sprites have no bloom, so they show as single bright pixels rather than painted glows.',
        'Each run is drawn for the unit\'s speed in the design (the Guard 144 su/s, the Agent and the Grenadier 192).',
        'Not made yet: attacks and deaths; the game doesn\'t draw them yet.',
    ],
    'gdo': [
        'Five models on the shared kit (<code>art/kit/gdo.py</code>): one scale, one palette, and a silhouette of its '
        'own for each: the shield, the long launcher, the toolbox, the drone\'s rotor rings.',
        'Player colour sits on parts that show from every side, as you asked of the concepts: the shield\'s rim and '
        'band, the launcher\'s bands, the toolbox, the trims on the pauldrons, the vest piping, the drone\'s strap.',
        'Brightness matched to the concepts at game size. The highlights come out a little cooler and bluer than in '
        'the paintings (the stage\'s bluish fill light); the base colours are warmed partway to make up for it.',
        'Each run is drawn for the unit\'s speed, so the feet stay planted: the Peacekeeper 144 su/s (72 with the '
        'shield up, shorter steps), the Rocketman 128. The Field Engineer and the Drone Operator are drawn at 144 too, '
        '"as the Peacekeeper", but their docs still give the old 64 su/s; I\'ve asked the Designer (A0005). Another '
        'answer means a re-render of the steps, not a new look.',
        'The game\'s player blue is brighter and more saturated than the concepts\' painted blue; that colour is the '
        'game\'s.',
        'Not made yet: attacks, deaths, and the Peacekeeper raising and lowering its shield (6 frames in the design). '
        'The game doesn\'t draw them yet.',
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
    'cults': '<b>To answer:</b> which of these are ready for the Director? And the Disciple\'s hood: keep the game\'s '
             'bright player colour, or ask the Director for a darker shade of it for cloth, as painted?',
    'syndicate': '<b>To answer:</b> which of the three are ready for the Director? And should they be bulkier above '
                 'the waist, as painted, or keep the block-outs\' slimmer proportions?',
    'gdo': '<b>To answer:</b> which of the five are ready for the Director? And is the raised shield clear enough, or '
           'should it be held higher and centred, or the carbine slung on the back?',
    'colonists': '<b>To answer:</b> can the Legionnaire\'s two forms go to the Director as the pipeline test\'s '
                 'infantry unit? And anything to change on the Slinger or the Psion?',
}
UNIT_NOTES = {
    'recruit_metabolism': [
        'The low crouch, the glowing veins and eyes, and the wrap\'s loose end streaming out behind, made thick enough '
        'to hold together edge-on. In full light it reads brighter than painted.'],
    'militant': [
        'The left hand holds the rear half of the handguard, not the fore-end as painted: the shared arm can\'t reach '
        'that far at this size, so the chest turns a little to the side instead. The rifle\'s old wood stays '
        'orange-brown, apart from a red player\'s colour (the red panels).'],
    'gunner': [
        'The long rifle rises above the head in every facing, as painted. Its bipod comes with the attack.'],
    'disciple': [
        'The hood and shawl in full player colour where the painting shades them navy. The glowing eyes are modelled '
        'larger than real eyes, the size they are painted, so they show at game size.'],
    'disciple_constitution': [
        'A short capelet ending at the upper chest, the crystal-studded arms bare below it, as C7-P-DC11 paints it.'],
    'guard': [
        'The level laser sits in the forearm housing, chunkier and aimed about 18° inward, as painted. Beside a red '
        'player\'s colour it still reads apart, a thin line against a flat panel (the red panels).',
        'The feet stand a little wider apart than in the block-out, to show the painted gap between the legs.'],
    'agent': [
        'C-AG32\'s double-ended pick: the handle rests on the shoulder and crosses the chest to the fist. From the east '
        'and east-north-east the pick covers the right shoulder, the least player colour of any facing.',
        'Its <code>muzzle</code> point stands where the pistol will be clipped onto the forearm to fire. Where the '
        'pick goes meanwhile we settle when the attack is drawn.'],
    'grenadier': [
        'The launcher on the mount we agreed: the closed sleeve, the strut, the receiver with its amber ready light, '
        'the housing through a collar, the ladder sight. Tilted 20° at rest (your range was 20 to 25°).',
        'A lighter gunmetal than the suit, as the painting\'s launcher reads at game size; a bandolier of five grenades '
        'with amber caps.'],
    'peacekeeper': [
        'The carbine, a bullpup made prominent as you asked, is held one-handed at the waist; the left hand holds the '
        'shield\'s grip, which the painting hides. The shield faces square to the front, as painted.'],
    'peacekeeper_shielded': [
        'No painting shows the shield up, so this pose is mine: the same shield raised square in front, its top above '
        'the helmet and its window at eye level, the carbine lowered along the right thigh. No muzzle point: it '
        'cannot attack.',
        'It reads clearly from the south, north, east and west, but only subtly from the south-east and north-west, '
        'where the shield\'s height is the only difference.'],
    'rocketman': [
        'Slimmer than the others and without armour plates, as you asked. The rest is as painted: wide bands on the '
        'launcher, goggles on the helmet, two spare missiles in the pack.'],
    'field_engineer': [
        'The toolbox rides his left shoulder as painted, a little bigger as you asked, held by the left hand. The '
        'hard-hat lamp and the torch\'s pilot flame glow the same for every player.',
        'No shoulder pads, as in the painting you chose, though the style guide gives blue pads to all four GDO units. '
        'Say if you want them added.'],
    'drone_operator': [
        'A woman\'s build: a narrower waist, slightly wider hips, a ponytail (too small to see at game size). The drone '
        'rides her back, light grey with a player-colour strap. She always carries it; whether she should look '
        'different once it is launched is a design question.'],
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
    'cults': dict(
        title='Cults Infantry Models', h1='The Cults\' infantry, modelled',
        lede='The Cults\' infantry as 3D models: the Recruit, the Militant, the Gunner and the Disciple, each plain and '
             'in its three augmented looks, built in Blender from the concepts you chose and rendered by the '
             'Director\'s render tool. Everything here is drawn the way the game draws sprites: the player colour '
             'tinted in, the ground shadow, 16 facings, the standing pose and the run on the stride. Once you approve '
             'them, the plain looks go to the Director; the augmented ones wait until the game can show a look per '
             'kind.'),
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

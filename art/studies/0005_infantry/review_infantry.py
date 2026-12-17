"""The infantry concepts, reviewed faction by faction: one page, a faction added at a time.

The user, 2026-12-16: "Can we do a faction by faction review of the infantry concepts 1 at a time". Each faction's
chosen concepts (the saved previews, artifacts/art_director/previews/<unit>/) side by side at one scale: the GDO's
previews are close-ups of their tile (review.CLOSE, three quarters of it), the other factions' the whole tile, so the
whole-tile ones are cut to the same close-up here, and the feet stand on one line. Then each at game size (the saved
64 px tile, always the whole tile) in its own blue and recoloured to red, as a second player would see it, with the
share of the figure in player colour; the faction together at true size; and my notes.

GDO player colour (the user on this page: "maybe not enough player color in general on some of those models"; see
gdo_colour.py): round 6, one rule for all four, was dropped; round 7, the user's own change per unit, each painted by
Nano Banana 2 and by OpenAI's gpt-image-2.6-sunburst, is shown from the working folder.

The Cults (the user, 2026-12-17: "We can do 4 lines of 4"): each unit's four looks, its augmentations, on one line. Each
painting is shifted so that its lowest foot stands on FEET: the Cults' augmented looks and the Disciple sit lower in
their frames (Constitution and the Disciple about 21 px at the close-up scale, Metabolism and Both about 61), and their
feet were cut off. The Colonists' frame starts higher (box): the Slinger's paintings sit 96 px lower in theirs (render.py
--lift 8) for its upright launcher, which stands well above its head; above the others' paintings, their own top
rows are mirrored (plain ground). Parts painted in the player's hue that keep one colour for every player (FIXED: the
Colonists' visors, the Psion's eyes and grey-blue face) are left out of the red and of the shares.

python3 review_infantry.py OUT_PATH WORK_DIR   (run from the repository root; writes OUT_PATH, the page, and
WORK_DIR/gdo7f/ with coded close-ups and CODES.txt)
"""
import base64
import io
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

PREVIEWS = 'artifacts/art_director/previews'
CLOSE = (128, 0, 896, 768)      # review.CLOSE: the close-up of a 1024 px tile
TEAM_HUE, TEAM_HALF = 155, 18   # the player-colour blue, on PIL's 0-255 hue scale (about 218 degrees), measured
RED_HUE = 0
TRUE_PX = 69                    # one 64 px tile at true size: a 1920 px screen shows 28 tiles across
FEET = 407                      # the line-up's feet line in the 512 px close-up (GDO's and the Syndicate's stand on it)
FIXED = {  # painted in the player's hue but the same for every player: boxes in the 512 px close-up (x0, y0, x1, y1).
    # The user, 2026-12-17, on the Colonists' visors and the Psion's eyes: "They shouldn't follow the player color";
    # the Psion's grey-blue face and the highlights in his hair fall in the hue too.
    'legionnaire/concept': [(246, 99, 288, 131)], 'legionnaire/concept_rifle': [(246, 100, 288, 130)],
    'slinger/concept': [(250, 165, 289, 188)], 'slinger/concept_rifle': [(248, 164, 296, 188)],
    'psion/concept': [(228, 62, 289, 130)]}
CULT_LOOKS = (('Base', 'concept'), ('Constitution', 'concept_constitution'), ('Metabolism', 'concept_metabolism'),
              ('Both', 'concept_both'))   # the Cults' four looks, one per augmentation (factions/cults/augmentation.md)

GDO_NAMES = {'pk': 'Peacekeeper', 'rm': 'Rocketman', 'fe': 'Field Engineer', 'do': 'Drone Operator'}
GDO_TILE_BOX = (20, 0, 56, 40)  # the figure's part of a 64 px tile (the line-up's box, in tile pixels)
GDO_ROUND7 = [  # (unit, the change, [(option, code, path in WORK_DIR)], the pick, whose: 'me' or 'you')
    ('pk', 'The blue trim on his shoulder plates and the blue rim of his shield, thicker. You liked OpenAI\'s rim, '
           'but found its blue too bright, so I brought it down; you chose the four units\' blue.',
     [('As chosen', 'G4-P-PK1', 'r4/gun_1_0.jpg'), ('Nano Banana 2', 'G7-N-PK1', 'gdo7/pk_1_0.jpg'),
      ('OpenAI', 'G7-O-PK1', 'gdo7_oai/pk_1_0.png'), ('OpenAI, in his own blue', 'G7-O-PK2', 'gdo7/pk_2_0.png'),
      ('OpenAI, in the four units\' blue', 'G7-O-PK3', 'gdo7/pk_3_0.png')], 'G7-O-PK3', 'you'),
    ('rm', 'A second blue band on the launcher, at its rear end; and a blue lining on his goggles.',
     [('As chosen', 'G2-P-RM', 'r2/gemini-3-pro-image_rocketman_0.jpg'),
      ('Band, Nano Banana 2', 'G7-N-RM1', 'gdo7/rm_1_0.jpg'), ('Band, OpenAI', 'G7-O-RM1', 'gdo7_oai/rm_1_0.png'),
      ('Goggles, Nano Banana 2', 'G7-N-RM2', 'gdo7/rm_2_0.jpg'), ('Goggles, OpenAI', 'G7-O-RM2', 'gdo7_oai/rm_2_0.png'),
      ('Both: G7-N-RM1 and RM2 together', 'G7-N-RM3', 'gdo7/rm_3_0.png')], None, 'me'),
    ('rm', 'Still not enough, you said; so on G7-N-RM3, a blue stripe along the launcher and blue piping on his vest. '
           'You dropped the stripe.',
     [('Band and goggles', 'G7-N-RM3', 'gdo7/rm_3_0.png'),
      ('Stripe, Nano Banana 2', 'G7-N-RM4', 'gdo7/rm_4_0.jpg'), ('Stripe, OpenAI', 'G7-O-RM4', 'gdo7_oai/rm_4_0.png'),
      ('Piping, Nano Banana 2', 'G7-N-RM5', 'gdo7/rm_5_0.jpg'), ('Piping, OpenAI', 'G7-O-RM5', 'gdo7_oai/rm_5_0.png'),
      ('Both: G7-N-RM4 and RM5 together', 'G7-N-RM6', 'gdo7/rm_6_0.png')], None, 'me'),
    ('rm', 'Instead of the stripe, the two bands thicker. You chose Nano Banana 2\'s.',
     [('Band and goggles', 'G7-N-RM3', 'gdo7/rm_3_0.png'),
      ('Wider, Nano Banana 2', 'G7-N-RM7', 'gdo7/rm_7_0.jpg'), ('Wider, OpenAI', 'G7-O-RM7', 'gdo7_oai/rm_7_0.png'),
      ('Wider, OpenAI, in the four units\' blue', 'G7-O-RM8', 'gdo7/rm_8_0.png')], 'G7-N-RM7', 'you'),
    ('fe', 'Kept as chosen: you said it looks mostly fine.',
     [('As chosen', 'G3-P-FE', 'r3/gemini-3-pro-image_field_engineer_0.jpg')], 'G3-P-FE', 'you'),
    ('do', 'More blue on the drone, or some on the chest. You chose Nano Banana 2\'s chest.',
     [('As chosen', 'G5-P-DO2', 'r5/woman_2_0.jpg'), ('Drone, Nano Banana 2', 'G7-N-DO1', 'gdo7/do_1_0.jpg'),
      ('Drone, OpenAI', 'G7-O-DO1', 'gdo7_oai/do_1_0.png'), ('Chest, Nano Banana 2', 'G7-N-DO2', 'gdo7/do_2_0.jpg'),
      ('Chest, OpenAI', 'G7-O-DO2', 'gdo7_oai/do_2_0.png')], 'G7-N-DO2', 'you'),
]
GDO_ROUND7_NOTES = [  # {code} with - as _: that painting's share of player colour
    'The Peacekeeper: OpenAI made the trim and the rim about as wide as asked (twice and three times); Nano Banana 2 '
    'widened them only a little. Your pick, G7-O-PK3, is OpenAI\'s with its blue brought to the four units\' (brightness '
    '133 of 255, from OpenAI\'s 174; his own is 96, the darkest of the four), its shading kept. He goes from {G4_P_PK1} '
    'to {G7_O_PK3} of the figure.',
    'The Rocketman: the second band and the goggles\' lining (G7-N-RM3, Nano Banana 2\'s goggles on its band) took him '
    'from {G2_P_RM} to {G7_N_RM3} of the figure; your pick, G7-N-RM7, Nano Banana 2\'s wider bands (the rear one now '
    'reaches almost to his helmet), to {G7_N_RM7}. He stays the least blue of the four, but the launcher, his biggest shape, now '
    'shows player colour at both ends from every side.',
    'The Drone Operator: your pick keeps her colour on her, which also holds while her drone is out. The flying drone, '
    'a unit of its own, will need player colour too; that is for its own asset.',
    'Nano Banana 2 against OpenAI: OpenAI followed the sizes better and left the ground alone, but it brightens the '
    'blue; Nano Banana 2 keeps the painting\'s own. OpenAI takes about 35 s an edit and costs about $0.06 (1,756 '
    'output tokens at $30 a million); Nano Banana 2 takes about 8 s.',
]

FACTIONS = [
    dict(key='gdo', name='GDO', status='Settled', box=(130, 10, 512, 425),
         units=[('Peacekeeper', 'Armour, rifle and shield', [('', 'peacekeeper/concept')]),
                ('Rocketman', 'Heavy launcher, little armour', [('', 'rocketman/concept')]),
                ('Field Engineer', 'Repairs and builds; no weapon', [('', 'field_engineer/concept')]),
                ('Drone Operator', 'Flies a suicide drone; no weapon', [('', 'drone_operator/concept')])],
         codes={'peacekeeper/concept': 'G4-P-PK1', 'rocketman/concept': 'G2-P-RM',
                'field_engineer/concept': 'G3-P-FE', 'drone_operator/concept': 'G5-P-DO2'},
         codes_final={'peacekeeper/concept': 'G7-O-PK3', 'rocketman/concept': 'G7-N-RM7',
                      'field_engineer/concept': 'G3-P-FE', 'drone_operator/concept': 'G7-N-DO2'},
         notes=['They read as one faction: dark uniforms and gunmetal, blue on the shoulders of all four, the same '
                'white triangle badge, and the same height.',
                'They read apart at game size by what each carries (the shield, the long tube, the blue toolbox, the '
                'drone on the back) and by what each wears over the chest (armour plates, webbing, a work vest with '
                'stripes, an armour vest).',
                'Player colour, after your changes: about {field_engineer/concept} of the Field Engineer, '
                '{peacekeeper/concept} of the Peacekeeper, {drone_operator/concept} of the Drone Operator and '
                '{rocketman/concept} of the Rocketman, on parts that show from many sides: the shield\'s rim, the '
                'launcher\'s bands, the toolbox, the vest piping. At first the Drone Operator and the Rocketman showed it '
                'in red only as a spot on a shoulder.',
                'The grounds differ: the Field Engineer\'s is greyer, with a dark stain, and the Drone Operator\'s has '
                'a smudge. Only the paintings have them; the game draws the models on its own terrain.'],
         round7=GDO_ROUND7, round7_notes=GDO_ROUND7_NOTES,
         settled='Settled on 16 Dec: the Peacekeeper G7-O-PK3, the Rocketman G7-N-RM7, the Field Engineer as chosen '
                 '(G3-P-FE) and the Drone Operator G7-N-DO2, now their saved concepts.'),
    dict(key='syndicate', name='Syndicate', status='Settled', box=(130, 10, 512, 425),
         units=[('Agent', 'Worker: gathers and builds; a pistol', [('', 'agent/concept')]),
                ('Guard', 'Basic laser infantry, hits ground and air', [('', 'guard/concept')]),
                ('Grenadier', 'Grenade launcher; the fastest infantry', [('', 'grenadier/concept')])],
         codes={'agent/concept': 'S6-C-AG32', 'guard/concept': 'S6-C-GU13', 'grenadier/concept': 'S6-C-GR187'},
         notes=['They read as one faction: black jumpsuits and hoods, the green eye light, dark steel exoskeletons '
                'on long legs, blue shoulders and upper sleeves, amber lights. They stand about a fifth taller than '
                'GDO\'s infantry: heavy infantry, 41 su across against 27.',
                'At game size the Agent reads by the pickaxe on its shoulder and the Guard by its red laser, held '
                'level under the forearm. The Grenadier\'s launcher is an under-barrel kind (the design\'s '
                'reference): a squared housing with a short, wide muzzle, hung from a strut under the forearm and '
                'tilted up a little for its lobbed shot, a graduated arc on the sleeve and one amber light on the '
                'receiver. It points where the unit faces, along the forearm, at the size it was painted '
                '(S6-C-GR187, your choice; shrunk to 0.8 and 0.65 it was S6-C-GR192 and GR193). At game size it is a grey block under the forearm with an amber spot, unlike the Guard\'s red '
                'laser.',
                'Player colour is even: about {agent/concept} of the Agent, {guard/concept} of the Guard and '
                '{grenadier/concept} of the Grenadier, on the shoulders and upper sleeves you chose. In red it reads '
                'as clearly as GDO\'s. I\'d keep it.',
                'The grounds match, unlike GDO\'s.'],
         settled='Settled on 17 Dec: the Agent S6-C-AG32, the Guard S6-C-GU13 on the canon legs and the Grenadier '
                 'S6-C-GR187, now their saved concepts.'),
    dict(key='cults', name='Cults', status='Settled', box=(130, 10, 512, 425),
         units=[('Recruit', 'Worker: gathers crystals by hand, builds', [(lb, f'recruit/{st}') for lb, st in CULT_LOOKS]),
                ('Militant', 'Basic combat infantry: a cheap rifle', [(lb, f'militant/{st}') for lb, st in CULT_LOOKS]),
                ('Gunner', 'Heavier-hitting: a heavy rifle; the slowest walker',
                 [(lb, f'gunner/{st}') for lb, st in CULT_LOOKS]),
                ('Disciple', 'Caster: Shroud and Mirage', [(lb, f'disciple/{st}') for lb, st in CULT_LOOKS])],
         codes={'recruit/concept': 'C2-N-RE5', 'recruit/concept_constitution': 'C3-P-RC',
                'recruit/concept_metabolism': 'C3-P-RM', 'recruit/concept_both': 'C3-P-RB2',
                'militant/concept': 'C4-N-MI7', 'militant/concept_constitution': 'C5-N-MC7',
                'militant/concept_metabolism': 'C5-N-MM17', 'militant/concept_both': 'C5-N-MB19',
                'gunner/concept': 'C4-N-GS', 'gunner/concept_constitution': 'C5-N-GC',
                'gunner/concept_metabolism': 'C5-N-GM', 'gunner/concept_both': 'C5-N-GB2',
                'disciple/concept': 'C6-N-DS4', 'disciple/concept_constitution': 'C7-P-DC11',
                'disciple/concept_metabolism': 'C7-P-DM1', 'disciple/concept_both': 'C7-N-DB'},
         notes=['They read as one faction: the Recruit\'s body under all four (thin, slightly stooped, baggy dark '
                'trousers, a ragged linen tunic, sandals and ankle wraps), the player colour on the head wrap, scarf, '
                'sash and knee patch, or on the Disciple\'s hood and shawl. Training is arming, so the Militant and '
                'the Gunner are the Recruit with a rifle, and each augmentation changes all four the same way: '
                'Constitution heavier, with crystal plates through the skin; Metabolism crouched, with glowing veins '
                'and the scarf streaming; Both bulkier still, with both.',
                'At game size they read apart by what they carry: the Recruit nothing (the crystals it gathers ride '
                'in its hands), the Militant its red-wood rifle at the hip, the Gunner the long rifle over its '
                'shoulder, standing above its head, the Disciple its hood and the staff with the glowing crystal. '
                'The looks read by the stance (Metabolism\'s crouch) and the cyan crystals.',
                'They carry the most player colour so far: from {recruit/concept} of the base Recruit and '
                '{disciple/concept} of the Disciple down to {militant/concept_both} of the Militant with Both (the '
                'GDO 10 to 25%, the Syndicate about 10%). The augmented looks lose some as the skin shows and the '
                'scarf thins, but keep it on the head, the sash and the patch, in both colours.',
                'To watch in the game: in red, the Militant\'s red-wood rifle sits near the player colour (at 64 px '
                'it is a few orange pixels by the red sash); in blue, the crystals\' cyan sits near the player '
                'colour and reads apart by its brightness (the crystal colour is still a placeholder).',
                'The Gunner\'s muzzle (37 su) and the Disciple\'s staff (39 su) stand above the heads: the sprite '
                'frame must allow them. The grounds differ a little: the Militant\'s Metabolism and Both and the '
                'Disciple\'s Constitution are darker. Only the paintings have them.'],
         settled='Settled on 17 Dec ("Ok these look good"): the sixteen looks, as chosen in the Cults rounds.'),
    dict(key='colonists', name='Colonists', status='Settled', box=(130, -40, 512, 425),
         units=[('Legionnaire', 'Two forms: a sabre or a rifle', [('Sabre', 'legionnaire/concept'),
                                                                   ('Rifle', 'legionnaire/concept_rifle')]),
                ('Slinger', 'Two forms: a missile salvo at air, or the rifle', [('Missile', 'slinger/concept'),
                                                                                 ('Rifle', 'slinger/concept_rifle')]),
                ('Psion', 'Elite psionic fighter: a glaive', [('', 'psion/concept')])],
         codes={'legionnaire/concept': 'L3-N-LC28', 'legionnaire/concept_rifle': 'L5-N-LG7',
                'slinger/concept': 'L10-P-SM37', 'slinger/concept_rifle': 'L5-N-LG56', 'psion/concept': 'L3-N-PS22'},
         notes=['They read as one faction: one species (dusky grey-blue skin, a slim tapering tail), pale pearl '
                'armour over dark joints, blue shoulder domes and chest plates (the Psion\'s layered guards '
                'instead), and weapons glowing violet: the sabre, the rifles\' muzzles, the launcher\'s '
                'generator, the glaive. The Legionnaire and the Slinger wear one kit, as you asked; the Psion, the '
                'elite, has dreadlocks under a forehead guard and layered arm guards.',
                'At game size they read apart by their weapons: the Legionnaire\'s violet sabre or the rifle at '
                'its shoulder, the Slinger\'s launcher over its left shoulder (raised and lit when it fires, upright '
                'behind its head with the rifle), the Psion\'s dark dreadlocks and long violet glaive. The tail '
                'shows on all of them, a line 1 to 2 px wide, and the pale armour stands out against the dirt more '
                'than any other faction\'s.',
                'Player colour: {slinger/concept} to {legionnaire/concept} of the figure, about the Syndicate\'s, '
                'on the shoulder domes and chest plates, the Psion\'s guards and the Slinger\'s launcher band '
                '(the Legionnaire with the sabre shows the most: in the rifle form the rifle covers its chest '
                'plate). In red, the domes read at once.',
                'The visors and the Psion\'s eyes glow one colour for every player, the pale blue they are '
                'painted in (your call, 17 Dec: "They shouldn\'t follow the player color"). The page\'s red now '
                'leaves them, and the Psion\'s grey-blue face, as painted, and the shares leave them out. At game '
                'size the eyes are a pixel.',
                'The Slinger\'s upright launcher stands well above its head, higher than the Gunner\'s muzzle and '
                'the Disciple\'s staff: its paintings were framed lower for it, the page gives the Colonists the '
                'headroom, and the sprite frame must allow it.'],
         settled='Settled on 17 Dec ("Looks good"): the Legionnaire L3-N-LC28 and L5-N-LG7, the Slinger '
                 'L10-P-SM37 and L5-N-LG56, the Psion L3-N-PS22, their eyes one pale blue for every player. All '
                 'four factions\' infantry are now settled; the models start with the Legionnaire.'),
]


def uri(im, fmt='JPEG'):
    buf = io.BytesIO()
    im.save(buf, fmt, **({'quality': 86, 'optimize': True} if fmt == 'JPEG' else {}))
    return f'data:image/{fmt.lower()};base64,' + base64.b64encode(buf.getvalue()).decode()


def team_weight(im, fixed=None):
    """How much each pixel is player colour: the blue's hue, saturated and not too dark; none inside fixed (a 0-1 mask
    of the parts that keep their colour for every player)."""
    h, s, v = (np.asarray(c).astype(float) for c in im.convert('HSV').split())
    d = np.abs((h - TEAM_HUE + 128) % 256 - 128)
    w = np.clip((TEAM_HALF - d) / 6, 0, 1) * np.clip((s - 60) / 50, 0, 1) * np.clip((v - 30) / 30, 0, 1)
    return w if fixed is None else w * (1 - fixed)


def fixed_mask(stem, size, tile=False):
    """FIXED's boxes for stem as a 0-1 mask over an image of size (w, h): the 512 px close-up, or with tile the whole
    64 px tile (the close-up is CLOSE of the 1024 px tile)."""
    m = np.zeros(size[::-1])
    for x0, y0, x1, y1 in FIXED.get(stem, ()):
        if tile:
            k = (CLOSE[2] - CLOSE[0]) / 512 / 16
            x0, x1, y0, y1 = (CLOSE[0] / 16 + x0 * k, CLOSE[0] / 16 + x1 * k, CLOSE[1] / 16 + y0 * k,
                              CLOSE[1] / 16 + y1 * k)
        m[round(y0):round(y1), round(x0):round(x1)] = 1      # the tile's pixels mostly inside
    return m


def recolour(im, fixed=None):
    """The player colour turned to red, as a second player would see it."""
    h, s, v = (np.asarray(c).astype(float) for c in im.convert('HSV').split())
    w = team_weight(im, fixed)[..., None]
    red = Image.merge('HSV', [Image.fromarray(x.astype(np.uint8)) for x in ((h + RED_HUE - TEAM_HUE) % 256, s, v)])
    a, b = np.asarray(im.convert('RGB')).astype(float), np.asarray(red.convert('RGB')).astype(float)
    return Image.fromarray((a * (1 - w) + b * w).astype(np.uint8))


def figure_mask(im):
    """The figure: what differs from the ground (the median of the bottom rows), shadows left out."""
    a = np.asarray(im.convert('RGB')).astype(float)
    g = np.median(a[int(a.shape[0] * 0.86):].reshape(-1, 3), axis=0)
    chroma = a / (a.sum(axis=2, keepdims=True) + 1)
    shadow = (np.abs(chroma - g / (g.sum() + 1)).sum(axis=2) < 0.05) & (a.sum(axis=2) < g.sum())
    return (np.linalg.norm(a - g, axis=2) > 45) & ~shadow


def team_share(im, fixed=None):
    """The share of the figure in player colour."""
    fig = figure_mask(im)
    return team_weight(im, fixed)[fig].sum() / max(fig.sum(), 1)


def feet_line(im):
    """The row of the figure's lowest foot in a 512 px close-up: the line-up shifts each painting to stand it on FEET."""
    rows = np.where(figure_mask(im)[:, 100:420].sum(axis=1) > 4)[0]
    return int(rows.max()) if len(rows) else FEET


def tile64(im):
    """A 1024 px tile at 64 px per tile."""
    return im.resize((64, 64), Image.BOX)


def close_preview(stem):
    """A saved preview at the close-up scale (512 px across three quarters of the tile), and its 64 px tile."""
    im = Image.open(os.path.join(PREVIEWS, stem + '.jpg')).convert('RGB')
    t = Image.open(os.path.join(PREVIEWS, stem + '_64px.png')).convert('RGB')
    T = np.asarray(t).astype(float)
    full = np.abs(np.asarray(im.resize((64, 64), Image.BOX)).astype(float) - T).mean()
    close = np.abs(np.asarray(im.resize((48, 48), Image.BOX)).astype(float) - T[0:48, 8:56]).mean()
    if full < close:  # the whole tile: cut out the close-up
        im = im.crop(tuple(v // 2 for v in CLOSE)).resize((512, 512), Image.LANCZOS)
    return im, t


def as_saved(im):
    """im as a saved preview stores it (JPEG, quality 88): JPEG spreads the blue at thin edges and raises its share by
    up to 2 points, so the working paintings are measured this way too, to match the line-up."""
    buf = io.BytesIO()
    im.save(buf, 'JPEG', quality=88)
    buf.seek(0)
    return Image.open(buf).convert('RGB')


def close_painting(path):
    """A 1024 px painting at the close-up scale, as a saved preview would hold it, and its 64 px tile."""
    im = Image.open(path).convert('RGB')
    if im.size != (1024, 1024):
        im = im.resize((1024, 1024), Image.LANCZOS)
    return as_saved(im.crop(CLOSE).resize((512, 512), Image.LANCZOS)), tile64(im)


def squad(tiles, scale, alt, cls='sq'):
    w = 64 * scale
    return ''.join(f'<img class="px {cls}" src="{uri(t, "PNG")}" width="{w}" height="{w}" alt="{alt[i]}">'
                   for i, t in enumerate(tiles))


def strip(tiles, scale, cls, names, fixed=None):
    """The tiles in blue, then in red."""
    reds = [recolour(t, f) for t, f in zip(tiles, fixed or [None] * len(tiles))]
    return (f'<div>{squad(tiles, scale, [n + ", blue" for n in names], cls)}</div>'
            f'<div>{squad(reds, scale, [n + ", red" for n in names], cls)}</div>')


def option_card(f, k, label, code, path, mine, whose='me'):
    """One option: the close-up, and the figure at game size in blue and red, three times enlarged."""
    c, t = close_painting(path)
    s = round(100 * team_share(c))
    crop = c.crop(f['box']).resize((256, 278), Image.LANCZOS)
    small = t.crop(GDO_TILE_BOX)
    w, h = small.width * 3, small.height * 3
    tb, tr = small.resize((w, h), Image.NEAREST), recolour(small).resize((w, h), Image.NEAREST)
    name = f'{GDO_NAMES[k]}, {label}'
    html = (f'<figure class="opt{" mine" if mine else ""}">'
            f'<img src="{uri(crop)}" width="256" height="278" alt="{name}">'
            f'<div class="two"><img class="px" src="{uri(tb, "PNG")}" width="{w}" height="{h}" '
            f'alt="{name}, at game size in blue, three times enlarged">'
            f'<img class="px" src="{uri(tr, "PNG")}" width="{w}" height="{h}" '
            f'alt="{name}, at game size in red, three times enlarged"></div>'
            f'<figcaption><span class="name">{label}</span><span class="meta"><code>{code}</code>'
            f'<span class="share">{s}%</span>'
            f'{"<span class=chip>" + ("My pick" if whose == "me" else "Your pick") + "</span>" if mine else ""}</span>'
            f'</figcaption></figure>')
    return html, c, t, s


def round7_html(f, work):
    """Round 7: for each unit, the options side by side; then my picks together against the chosen ones."""
    out = os.path.join(work, 'gdo7f')
    os.makedirs(out, exist_ok=True)
    rows, chosen, picks, shares = '', [], [], {}
    with open(os.path.join(out, 'CODES.txt'), 'w') as codes:
        for k, change, options, pick, whose in f['round7']:
            cards = ''
            for label, code, p in options:
                html, c, t, s = option_card(f, k, label, code, os.path.join(work, p), code == pick and len(options) > 1,
                                            whose)
                cards += html
                c.save(os.path.join(out, code + '.jpg'), quality=92)
                codes.write(f'{code}\t{p}\t{GDO_NAMES[k]}, {label}\n')
                shares[code.replace('-', '_')] = f'{s}%'
                if label == 'As chosen':
                    chosen.append(t)
                if code == pick:
                    picks.append(t)
            rows += (f'<div class="rule"><div class="rhead"><h4>{GDO_NAMES[k]}</h4><p class="muted">{change}</p></div>'
                     f'<div class="opts">{cards}</div></div>')
    names = list(dict.fromkeys(GDO_NAMES[k] for k, *_ in f['round7']))  # a unit may have more than one row
    notes = ''.join(f'<li>{n.format(**shares)}</li>' for n in f['round7_notes'])
    return f'''<div class="block"><h3>Your changes, painted</h3>
    <p class="muted">Each painted by Nano Banana 2 and by OpenAI. Under each, the unit at game size, enlarged three times, in blue and in red; the number is the share of the figure in player colour. The helmet, shoulder and chest rules I painted first are dropped.</p>
    {rows}</div>
  <div class="block"><h3>The picks together</h3><p class="muted">As chosen, then the picks (yours and mine): at true size, then twice enlarged, in blue and in red.</p>
    <div class="cmp"><p class="lbl">As chosen</p><div class="squad">{strip(chosen, 1, "true", names)}</div>
      <p class="lbl">The picks</p><div class="squad">{strip(picks, 1, "true", names)}</div>
      <p class="lbl">As chosen</p><div class="squad">{strip(chosen, 2, "sq", names)}</div>
      <p class="lbl">The picks</p><div class="squad">{strip(picks, 2, "sq", names)}</div></div></div>
  <div class="block notes"><h3>Notes on your changes</h3><ul>{notes}</ul></div>'''


def crop_padded(im, box):
    """im cropped to box; above its top edge, its own top rows mirrored: a painting shifted to stand on the feet line
    may need headroom above it (the Colonists' frame, for the Slinger's upright launcher). Whatever of the figure the
    mirror catches, with a margin for its glow (the Psion's glaive tip), is filled with the ground beside it."""
    x0, y0, x1, y1 = box
    if y0 >= 0:
        return im.crop(box)
    a = np.asarray(im)
    band = a[-y0:0:-1].copy()                          # the top rows, mirrored
    fig = figure_mask(im)[-y0:0:-1].astype(np.uint8) * 255
    fig = np.asarray(Image.fromarray(fig).filter(ImageFilter.MaxFilter(13))) > 0
    for shift in (80, -80, 160, -160):
        moved, there = np.roll(band, shift, axis=1), np.roll(fig, shift, axis=1)
        take = fig & ~there
        band[take] = moved[take]
        fig &= ~take
    return Image.fromarray(np.concatenate([band, a])).crop((x0, 0, x1, y1 - y0))


def faction_html(f, work):
    if 'units' not in f:
        return ''
    looks = [(u, role, label, stem) for u, role, ls in f['units'] for label, stem in ls]
    shares, lineup, tiles, squad_t, squad_f, prev = {}, '', '', [], [], None
    for unit, role, label, stem in looks:
        im, t = close_preview(stem)
        fx, ft = fixed_mask(stem, im.size), fixed_mask(stem, t.size, tile=True)
        shares[stem] = f'{round(100 * team_share(im, fx))}%'
        name = unit + (f' ({label})' if label else '')
        code = f.get('codes_final', f.get('codes', {})).get(stem)
        x0, y0, x1, y1 = f['box']
        dy = feet_line(im) - FEET
        c = crop_padded(im, (x0, y0 + dy, x1, y1 + dy))
        lineup += (f'<figure><img src="{uri(c)}" width="{c.width}" height="{c.height}" alt="{name}, concept painting">'
                   f'<figcaption><span class="name">{name}</span>'
                   f'{f"<span class=role>{role}</span>" if unit != prev else ""}'
                   f'{f"<code>{code}</code>" if code else ""}</figcaption></figure>')
        tb, tr = t.resize((192, 192), Image.NEAREST), recolour(t, ft).resize((192, 192), Image.NEAREST)
        tiles += (f'<figure><div class="two"><img class="px" src="{uri(tb, "PNG")}" width="192" height="192" '
                  f'alt="{name} at game size in blue, three times enlarged"><img class="px" src="{uri(tr, "PNG")}" '
                  f'width="192" height="192" alt="{name} at game size in red, three times enlarged"></div>'
                  f'<figcaption><span class="name">{name}</span><span class="share">player colour '
                  f'{shares[stem]} of the figure</span></figcaption></figure>')
        squad_t.append(t)
        squad_f.append(ft)
        prev = unit
    names = [u + (f' ({lb})' if lb else '') for u, _, lb, _ in looks]
    notes = ''.join(f'<li>{n.format(**shares)}</li>' for n in f['notes'])
    k = f['key']
    extra = round7_html(f, work) if 'round7' in f else ''
    if extra and 'settled' in f:
        extra = (f'<details class="history"><summary>How {f["name"]}\'s player colour was settled</summary>'
                 f'<div class="hist">{extra}</div></details>')
    closing = (f'<p class="ask"><b>To answer:</b> {f["ask"]}</p>' if 'ask' in f
               else f'<p class="ask settled">{f.get("settled", "")}</p>')
    return f'''<section class="faction" aria-labelledby="{k}">
  <header class="fhead"><h2 id="{k}">{f['name']}</h2><span class="chip">{f['status']}</span></header>
  <div class="block"><h3>The line-up</h3><p class="muted">The chosen concept paintings at one scale.</p>
    <div class="lineup">{lineup}</div></div>
  <div class="block"><h3>At game size, in two players' colours</h3><p class="muted">The 64 px tile, enlarged three times: in blue, and with the blue turned to red.</p>
    <div class="tiles">{tiles}</div></div>
  <div class="block"><h3>Together at true size</h3><p class="muted">One tile each, at the size a 1920 px screen shows it.</p>
    <div class="squad">{strip(squad_t, 1, "true", names, squad_f)}</div></div>
  <div class="block notes"><h3>My notes</h3><ul>{notes}</ul></div>
  {extra}
  {closing}
</section>'''


def main(path, work):
    progress = ''.join(f'<li><a href="#{f["key"]}">{f["name"]}</a><span class="chip">{f["status"]}</span></li>'
                       if 'units' in f else f'<li><span>{f["name"]}</span><span class="chip dim">{f["status"]}</span></li>'
                       for f in FACTIONS)
    body = ''.join(faction_html(f, work) for f in FACTIONS)
    html = f'''<title>Infantry Review</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@600&family=IBM+Plex+Sans:wght@400;500&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* A review sheet, one faction at a time: the line-up at one scale, the tiles in two colours, the squad, my notes. */
:root {{
  --bg: #eef0ee; --panel: #ffffff; --fg: #1d2321; --muted: #5d6763; --line: #d3d8d5; --accent: #2b6f62;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, "SFMono-Regular", monospace;
}}
@media (prefers-color-scheme: dark) {{ :root:not([data-theme="light"]) {{
  --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }} }}
:root[data-theme="dark"] {{ --bg: #151a19; --panel: #1d2422; --fg: #e3e8e5; --muted: #98a39e; --line: #2e3835; --accent: #6cc3b0; color-scheme: dark }}
body {{ background: var(--bg); color: var(--fg); font-family: var(--body); line-height: 1.5; margin: 0;
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 48px }}
main {{ max-width: 1440px; margin: 0 auto; display: grid; gap: 28px }}
.intro {{ display: grid; gap: 8px; max-width: 75ch }}
.eyebrow {{ margin: 0; font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
h1, h2, h3, h4 {{ font-family: var(--display); font-weight: 600; margin: 0; letter-spacing: .01em; text-wrap: balance }}
h1 {{ font-size: 1.9rem }}
h2 {{ font-size: 1.5rem }}
h3 {{ font-size: 1.05rem }}
h4 {{ font-size: .95rem }}
p {{ margin: 0 }}
.muted {{ color: var(--muted) }}
a {{ color: var(--accent) }}
a:focus-visible {{ outline: 2px solid var(--accent); outline-offset: 2px }}
code {{ font: .72rem var(--mono); color: var(--muted) }}
.progress {{ list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px 20px }}
.progress li {{ display: flex; align-items: baseline; gap: 8px; font-weight: 500 }}
.chip {{ font: 500 .72rem var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--accent);
  border: 1px solid var(--accent); border-radius: 999px; padding: 1px 8px }}
.chip.dim {{ color: var(--muted); border-color: var(--line) }}
.faction {{ display: grid; gap: 22px }}
.fhead {{ display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; border-bottom: 1px solid var(--line); padding-bottom: 6px }}
.block {{ display: grid; gap: 10px }}
.lineup, .tiles {{ display: grid; gap: 10px; grid-template-columns: repeat(4, minmax(0, 1fr)) }}
figure {{ margin: 0; display: grid; gap: 6px; min-width: 0; align-content: start }}
figure img {{ display: block; width: 100%; max-width: 100%; height: auto; border-radius: 4px }}
figcaption {{ display: grid; gap: 0 }}
.name {{ font-weight: 500 }}
.role, .share {{ font-size: .85rem; color: var(--muted) }}
.share {{ font-family: var(--mono); font-size: .78rem; font-variant-numeric: tabular-nums }}
.two {{ display: flex; gap: 6px }}
.two img {{ width: calc(50% - 3px) }}
.px {{ image-rendering: pixelated; border-radius: 0 }}
.squad {{ display: flex; flex-wrap: wrap; gap: 16px }}
.squad div {{ display: flex; flex-wrap: wrap }}
.squad img.true {{ width: {TRUE_PX}px; height: {TRUE_PX}px; border-radius: 0 }}
.squad img.sq {{ width: min(128px, 21vw); height: auto; border-radius: 0 }}
.rule {{ display: grid; gap: 8px; padding-block: 10px; border-top: 1px solid var(--line) }}
.rhead {{ display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px }}
.opts {{ display: grid; gap: 14px; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)) }}
.opt {{ padding: 6px; border: 1px solid transparent; border-radius: 6px }}
.opt.mine {{ border-color: var(--accent) }}
.meta {{ display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 8px }}
.cmp {{ display: grid; grid-template-columns: max-content 1fr; gap: 8px 14px; align-items: center }}
.lbl {{ font-weight: 500; font-size: .9rem }}
.notes ul {{ margin: 0; padding-left: 1.2rem; display: grid; gap: 6px; max-width: 80ch }}
.ask {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 10px 14px; max-width: 80ch }}
.ask.settled {{ border-color: var(--accent) }}
.history {{ border-top: 1px solid var(--line); padding-top: 10px }}
.history summary {{ cursor: pointer; font-family: var(--display); font-weight: 600; font-size: 1.05rem }}
.history summary:focus-visible {{ outline: 2px solid var(--accent); outline-offset: 2px }}
.hist {{ display: grid; gap: 22px; margin-top: 12px }}
@media (max-width: 900px) {{ .lineup, .tiles {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
@media (max-width: 600px) {{ .cmp {{ grid-template-columns: 1fr }} }}
@media (max-width: 380px) {{ .squad img.true {{ width: 60px; height: 60px }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Space Crystals · infantry concepts · one faction at a time</p>
    <h1>Infantry Review</h1>
    <p>Each faction's chosen infantry concepts together, to check that they belong to one faction and that they can be told apart in a fight. The paintings are shown at one scale, their feet on one line.</p>
    <ul class="progress" aria-label="Factions">{progress}</ul>
  </div>
  {body}
  <p class="muted">Built by <code>art/studies/0005_infantry/review_infantry.py</code> from the saved previews in <code>artifacts/art_director/previews/</code> and the working paintings. The red is the blue turned in hue, so the player colour may differ a little from the game's. Shares count the figure without its shadow. Codes: the faction and the round (G GDO, S Syndicate, C Cults, L Colonists), then the maker (P Nano Banana Pro, N Nano Banana 2, O OpenAI, B a block-out, C a composite of these), then the unit.</p>
</main>
'''
    open(path, 'w').write(html)
    print(path, f'{len(html) // 1024} KB')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])

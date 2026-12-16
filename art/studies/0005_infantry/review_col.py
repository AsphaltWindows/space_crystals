"""Study 0005 Colonists review page: the Legionnaire, the base of the Colonists' look.

Round 9 (edits prompts_col9e/), on top: the pair the user chose on 2026-12-16, L3-N-LC28 + L5-N-LG7, after the
sword form's holstered gun was made the one the rifle form holds.
Round 8 (edits prompts_col8e/), folded: the tail in its earlier shape from the lower root, a little shorter, and the
gun holstered as in L3-N-LC5.
Round 7 (edits prompts_col7e/), folded: the user's four changes to round 6's pair (L6-N-LG's gun, the sabre higher
at the hip, the tail starting lower, the eyes glowing alike), by Pro edits one or two changes at a time.
Round 6 (figures_col6.py, prompts_col6/, edits prompts_col6e/), folded: the gun fired from the shoulder with both
hands, the user's ask after picking L3-N-LC5's sword. Round 5 below it, folded.

Round 5 (figures_col5.py, prompts_col5/, edits prompts_col5e/), on top: the Legionnaire's two forms as pairs, the sword
form from Pro edits of the user's pick L3-N-LC1 (a smaller gun; the blade smoother, longer or both) and the rifle form
painted over a new block-out with L3-N-LC1 as the look reference, or edited from L3-N-LC1. Then the pick and the bulky
gun, and rounds 4 to 2, folded.

Round 3 (figures_col3.py, prompts_col3/), on top: the user, on round 2: "L2-N-LR looks close though"; "Let's make
the skull shape a little more reliable [relatable, I read] as well... And maybe give them a helmet". L2-N-LR's look
with a skull closer to a human's, bare, in an open-faced helmet and in a closed one; the gun holstered lower.
Round 2 (figures_col2.py, prompts_col2/), below and folded: the user found round 1's Legionnaire "a little too pale
and smooth" (2026-12-16), so three skins by both models over a new, slimmer body.

python3 review_col.py OUT_DIR   (OUT_DIR holds r1/, inputs/, col2/, inputs_col2/, col3/, inputs_col3/ and
col3_ref_lr.jpg from render.py, make_inputs.py and run.sh; writes OUT_DIR/colonists_infantry.html)
"""
import os
import sys

from PIL import Image

from review import MODELS, tile, uri
from review_r2 import PX, TRUE, card, code, painting, shot

ROUND = 'col2'
HEAD = (440, 60, 680, 330)  # the head and chest in a 1024 px painting
ROUND3 = 'col3'
HEAD3 = (430, 40, 690, 330)  # round 3's helmets reach higher
HEADS3 = [
    ('legionnaire_bare', 'Bare', 'The skull bare: high and rounded, a little longer at the back than a human\'s, '
     'with L2-N-LR\'s ridged brow and cheekbones.'),
    ('legionnaire_open', 'Open helmet', 'An open-faced helmet of the suit\'s pearl armour over the top and back of the '
     'skull, cheek guards, and a low crest in player colour along the top; the face shows.'),
    ('legionnaire_closed', 'Closed helmet', 'A closed pearl helmet over the whole head, a dark visor across the front '
     'that the eyes glow through.'),
]
# Round 4 (figures_col4.py, prompts_col4e/): the user, on round 3: "Those heads are still a bit too long. Also the
# tail is too thick". Pro edits of round 3's three heads, each by words alone and with round 4's block-out head as
# the target outline: (head, before code, before file, block-out key, [(code, file, label)]).
EDITS4 = [
    ('Bare', 'L3-N-LB2', 'col3e/L3-N-LB2.jpg', 'legionnaire_bare4',
     [('L3-N-LB4', 'col4e/L3-N-LB4.jpg', 'By words'), ('L3-N-LB5', 'col4e/L3-N-LB5.jpg', 'With the outline')]),
    ('Open helmet', 'L3-N-LO', 'col3/gemini-3.1-flash-image_legionnaire_open_0.jpg', 'legionnaire_open4',
     [('L3-N-LO1', 'col4e/L3-N-LO1.jpg', 'By words'), ('L3-N-LO2', 'col4e/L3-N-LO2.jpg', 'With the outline')]),
    ('Closed helmet', 'L3-N-LC', 'col3/gemini-3.1-flash-image_legionnaire_closed_0.jpg', 'legionnaire_closed4',
     [('L3-N-LC1', 'col4e/L3-N-LC1.jpg', 'By words'), ('L3-N-LC2', 'col4e/L3-N-LC2.jpg', 'With the outline')]),
]
# The user's pick (2026-12-16): "L3-N-LC1 looks good assuming that's with a helmet" (it is: the closed helmet). Its gun is
# a slim pistol, the design's is bulky, thick and short: two Pro edits of L3-N-LC1 (prompts_col4e/lcg_*).
PICK = ('L3-N-LC1', 'col4e/L3-N-LC1.jpg', 'Your pick: the closed helmet')
GUNFIX = [('L3-N-LC3', 'col4e/L3-N-LC3.jpg', 'The bulky gun, by words'),
          ('L3-N-LC4', 'col4e/L3-N-LC4.jpg', "The bulky gun, after L3-N-LO1's")]
GUN = (300, 200, 520, 440)  # the right hip and the gun
# Round 9: the user, on round 8's pair (2026-12-16): "This is good but now the guns look different. I'd like the gun he's
# holding to be holstered in that manner. Otherwise this is good and we can move onto the slinger".
PAIR9 = [('L3-N-LC28', 'col9e/L3-N-LC28.jpg', 'Sword form: L3-N-LC28'), ('L5-N-LG7', 'col8e/L5-N-LG7.jpg', 'Rifle form: L5-N-LG7')]
GUNS9 = [('L3-N-LC27', 'col8e/L3-N-LC27.jpg', (330, 200, 580, 520)), ('L3-N-LC28', 'col9e/L3-N-LC28.jpg', (330, 200, 580, 520)),
         ('L5-N-LG7', 'col8e/L5-N-LG7.jpg', (470, 160, 780, 310))]

# Round 8: the user, on round 7's pair (2026-12-16): "this looks better but let's adjust the tail to be in the original shape
# (maybe a little shorter since it starts lower now) and the way that the guy [gun] is holstered seems a bit strange. If we
# could fullow the L3-N-LC5 example for gun hostering that would be good".
PAIR8 = [('L3-N-LC27', 'col8e/L3-N-LC27.jpg', 'Sword form: L3-N-LC27'), ('L5-N-LG7', 'col8e/L5-N-LG7.jpg', 'Rifle form: L5-N-LG7')]
BEFORE8 = [('L3-N-LC18', 'col7e/L3-N-LC18.jpg'), ('L5-N-LG5', 'col7e/L5-N-LG5.jpg')]
STEPS8 = [
    ('Rifle form', [('L5-N-LG5', 'col7e/L5-N-LG5.jpg', 'Round 7'), ('L5-N-LG7', 'col8e/L5-N-LG7.jpg', 'The tail as before, shorter'),
                    ('L5-N-LG8', 'col8e/L5-N-LG8.jpg', 'A second sample')]),
    ('Sword form', [('L3-N-LC18', 'col7e/L3-N-LC18.jpg', 'Round 7'), ('L3-N-LC22', 'col8e/L3-N-LC22.jpg', 'Holstered as in L3-N-LC5'),
                    ('L3-N-LC27', 'col8e/L3-N-LC27.jpg', 'The tail as before, shorter'),
                    ('L3-N-LC26', 'col8e/L3-N-LC26.jpg', 'A second sample')]),
    ('From L3-N-LC5', [('L3-N-LC5', 'col5e/L3-N-LC5.jpg', 'Your sword form'),
                       ('L3-N-LC21', 'col8e/L3-N-LC21.jpg', 'L6-N-LG\'s look, eyes glowing'),
                       ('L3-N-LC25', 'col8e/L3-N-LC25.jpg', 'Root lowered: too long')]),
]
TAIL8 = (60, 180, 580, 620)  # the hips and the whole tail
NOTES8 = [
    '<b>The tail</b> has its earlier shape again: from its root, now low behind the seat, it arcs out and curves down to a '
    'thin tip on the ground, a little shorter than before. Round 7\'s had become a long, low sweep with its tip curling '
    'up. A crop of L3-N-LC5\'s tail was the reference for the shape, in both forms.',
    '<b>The holster</b> follows L3-N-LC5: the gun sits snug at the right hip, its grip up by the hip, ending at mid-thigh, '
    'instead of dangling to the knee. A crop of L3-N-LC5\'s hip was the reference (L3-N-LC22).',
    'I also tried the other way round, from L3-N-LC5 itself: its gun restyled to L6-N-LG\'s look and its eyes set glowing '
    '(L3-N-LC21), then its tail\'s root moved down. Asked only to lower the root, Pro made the tail longer (L3-N-LC24, '
    'LC25), so the pair comes from L3-N-LC22 instead.',
    'The eyes, the gun at the shoulder and the sabre at the belt are as in round 7.',
]

# Round 7: the user, on round 6's pair (2026-12-16): "I like your picks but let's have a gun that looks more like L6-N-LG
# and have the sword be higher at the hip. also the tail feels like it starts a little hihg on the body", then "also in
# you pick the eyes are glowing in 1 and not the other".
PAIR7 = [('L3-N-LC18', 'col7e/L3-N-LC18.jpg', 'Sword form: L3-N-LC18'), ('L5-N-LG5', 'col7e/L5-N-LG5.jpg', 'Rifle form: L5-N-LG5')]
BEFORE7 = [('L3-N-LC11', 'col6e/L3-N-LC11.jpg'), ('L5-N-LG1', 'col6e/L5-N-LG1.jpg')]
STEPS7 = [
    ('Rifle form', [('L5-N-LG1', 'col6e/L5-N-LG1.jpg', 'Round 6'), ('L5-N-LG3', 'col7e/L5-N-LG3.jpg', 'L6-N-LG\'s gun'),
                    ('L5-N-LG4', 'col7e/L5-N-LG4.jpg', 'The gun shorter'),
                    ('L5-N-LG5', 'col7e/L5-N-LG5.jpg', 'Sabre higher, tail lower')]),
    ('Sword form', [('L3-N-LC11', 'col6e/L3-N-LC11.jpg', 'Round 6'), ('L3-N-LC13', 'col7e/L3-N-LC13.jpg', 'L6-N-LG\'s gun'),
                    ('L3-N-LC16', 'col7e/L3-N-LC16.jpg', 'Eyes glowing, tail lower'),
                    ('L3-N-LC18', 'col7e/L3-N-LC18.jpg', 'Eyes matched')]),
]
EYES7 = (450, 70, 630, 210)   # the visor
HIPS7 = (280, 240, 540, 480)  # the hips: the sheathed sabre or the holstered gun, and the tail's root
NOTES7 = [
    '<b>The gun</b> is now L6-N-LG\'s: chunky and boxy, short and thick, with a blunt muzzle that glows violet. A crop of '
    'it was the reference for both forms. At the shoulder it first came out too long (L5-N-LG2, LG3), so a second edit '
    'shortened it (L5-N-LG4). Holstered at the hip in the sword form, its muzzle stays dark.',
    '<b>The sabre</b> in the rifle form now hangs from the belt, its hilt at the waist and the scabbard angled back behind '
    'the hip, instead of down the leg to the knee. L5-N-LG6, a second sample, angles it a little steeper.',
    '<b>The tail</b> now comes out low in both forms, behind the seat, level with the tops of the thighs. Our 3D '
    'block-outs already root it there; the paintings had drifted it up to the belt.',
    '<b>The eyes</b> now glow alike: small, bright pale cyan eyes inside the dark visor, with a faint halo. Asked to glow, '
    'the sword form first overdid it, with cyan spilling over the whole helmet, so its eyes were matched to a crop of '
    'the rifle form\'s visor (L3-N-LC18).',
    'Asked for several changes at once, Pro made only some: the gun changed, but the sabre and the tail stayed put. One or '
    'two changes per edit worked.',
]

# Round 6: the user, after round 5: "I kike [like] the LC5 sword", then "I want the gun to be something that's shot from
# the shoulder (2 hands)".
PAIR6 = [('L3-N-LC11', 'col6e/L3-N-LC11.jpg', 'Sword form: L3-N-LC11'), ('L5-N-LG1', 'col6e/L5-N-LG1.jpg', 'Rifle form: L5-N-LG1')]
SWORDS6 = [('L3-N-LC5', 'col5e/L3-N-LC5.jpg', 'Your sword form'), ('L3-N-LC9', 'col6e/L3-N-LC9.jpg', 'The rifle at the hip'),
           ('L3-N-LC11', 'col6e/L3-N-LC11.jpg', 'L5-N-LG1\'s rifle at the hip'), ('L3-N-LC10', 'col6e/L3-N-LC10.jpg', 'The rifle on the back')]
RIFLES6 = [('L6-B-LG', 'inputs_col6/legionnaire_rifle6.png', 'Our block-out'), ('L6-N-LG', 'col6e/L6-N-LG.jpg', 'Painted over it'),
           ('L6-P-LG', 'col6e/L6-P-LG.jpg', 'Painted over it, Pro'), ('L5-N-LG1', 'col6e/L5-N-LG1.jpg', 'L5-N-LG, edited')]
HOLSTER6 = (330, 80, 730, 520)   # the hip, the back and the shoulders
SHOULDER6 = (360, 90, 780, 470)  # the rifle at the shoulder
NOTES6 = [
    '<b>"Shot from the shoulder (2 hands)"</b>: I read it as a rifle braced against the shoulder, not a launcher resting on '
    'top of it. The design makes an over-the-shoulder launcher the Slinger\'s main tell, and says both the Legionnaire '
    '(Rifle) and the Slinger (Rifle) hold a rifle.',
    '<b>The rifle form.</b> A new block-out, L6-B-LG, raises a short, thick rifle to the right shoulder. Both models painted '
    'over it with L3-N-LC5 as the look reference, but L6-N-LG and L6-P-LG hold the rifle low at the waist instead. '
    'L6-N-LG\'s eyes also glow violet, and L6-P-LG\'s sheathed blade glows as if it were drawn. L5-N-LG1, round 5\'s rifle '
    'form edited by words, is the one that fires from the shoulder: the stock braced at the right shoulder, the rifle '
    'level and aimed, both hands on it.',
    '<b>The sword form</b> is your L3-N-LC5, changed only at the gun, which is now the rifle, put away. L3-N-LC9 hangs it at '
    'the right hip. L3-N-LC11 makes it L5-N-LG1\'s rifle, from a crop of it, so that both forms carry one gun. L3-N-LC10 '
    'slings it on the back, but its muzzle then rises past the left shoulder, the Slinger\'s tell, so not that one.',
    'L5-N-LG1\'s rifle is longer than the one at the hip in L3-N-LC11, and longer than the design\'s "not too long". '
    'If you like the pair, I would shorten it to match, so that both forms carry the same short rifle.',
    'At 64 px the forms read apart: the sword form by its violet arc, the rifle form by a dark bar level with the '
    'shoulders, with a violet point at its muzzle.',
]

# Round 5: the user, on L3-N-LC1 and its gun fixes (2026-12-16): "I think the gun needs to be smaller and we probably
# need to make the images in pairs. 1 holding rifle 1 holding sword. I like the new tail. The sword can be a bit longer
# maybe? I'm not sure or a smoother shape".
# The user: "I like the LC5 sword" (2026-12-16): the sword form is L3-N-LC5; the rifle form is still open (my pick L5-N-LG).
PAIR = [('L3-N-LC5', 'col5e/L3-N-LC5.jpg', 'Sword form: L3-N-LC5'), ('L5-N-LG', 'col5e/L5-N-LG.jpg', 'Rifle form: L5-N-LG')]
SWORDS = [('L3-N-LC1', 'col4e/L3-N-LC1.jpg', 'Before'), ('L3-N-LC5', 'col5e/L3-N-LC5.jpg', 'A smoother blade'),
          ('L3-N-LC6', 'col5e/L3-N-LC6.jpg', 'A longer blade'), ('L3-N-LC7', 'col5e/L3-N-LC7.jpg', 'Longer and smoother')]
RIFLES = [('L5-B-LG', 'inputs_col5/legionnaire_rifle5.png', 'Our block-out'),
          ('L5-N-LG', 'col5e/L5-N-LG.jpg', 'Painted over it'), ('L5-P-LG', 'col5e/L5-P-LG.jpg', 'Painted over it, Pro'),
          ('L3-N-LC8', 'col5e/L3-N-LC8.jpg', 'L3-N-LC1, edited')]
BLADE = (330, 60, 740, 470)   # the sabre and the holstered gun
RIFLE = (330, 230, 720, 640)  # the gun in the hands and the sheathed sabre
NOTES5 = [
    '<b>The gun</b> is smaller than L3-N-LC3\'s launcher: compact, about a forearm long and a little thicker, with a short, '
    'blunt barrel. It is still thick and not long, as the design asks ("bulky, not too long but thick"), only smaller. '
    'The same gun hangs holstered at the right hip in the sword form and is held in both hands in the rifle form.',
    '<b>The tail</b> is unchanged.',
    '<b>The blade.</b> L3-N-LC5 smooths it into one clean curve, at the same length. L3-N-LC6 makes it about a quarter longer. '
    'L3-N-LC7 does both. Pro changed nothing else. At 64 px the longer blades read best: a long violet arc '
    'beside the body.',
    '<b>The rifle form</b> follows the design: "in Rifle form the sabre is sheathed at the hip". I made a new block-out, '
    'L5-B-LG, with round 4\'s body, closed helmet and tail. It holds the gun in both hands at the waist, and the sabre hangs in a scabbard at the '
    'right hip. Both models painted over it, with L3-N-LC1 as the look reference. L3-N-LC8 is instead a Pro edit of '
    'L3-N-LC1, by words.',
    'L5-N-LG keeps L3-N-LC1\'s look, the pale cyan eyes and the compact gun, so it makes the best pair. L5-P-LG\'s eyes glow '
    'violet. L3-N-LC8 holds a longer carbine than the gun the sword form carries.',
    'At 64 px the two forms read apart. The sword form shows its long violet arc. The rifle form shows a dark gun at the waist '
    'with a violet point at the muzzle, and the pale scabbard down the leg. L5-N-LG\'s muzzle flares a little, as if '
    'firing; a sprite would keep it faint at rest and flash only when firing.',
]
NOTES4 = [
    'By words, Pro shortened all three heads and kept their look (L3-N-LB4, L3-N-LO1, L3-N-LC1): the skulls are now '
    'round and about a human\'s length; the open helmet keeps its crest and cheek guards, the closed one its faceplate '
    'and visor.',
    'With the block-out as the outline, Pro copied its plain look as well: L3-N-LC2\'s helmet became our grey egg with '
    'dot eyes, and L3-N-LO2 got a flat box for a cheek guard. Only the bare one, L3-N-LB5, came out well, its skull a '
    'little fuller than L3-N-LB4\'s.',
    'The tail is about half as thick in all six, tapering to a thin tip, with the same length and curve; its shadow '
    'thinned with it.',
    'At 64 px the thinner tail is a line one or two pixels wide: still visible, but fainter than before. The tail is '
    'the Colonists\' clearest tell at game size, so I\'d keep it no thinner than this.',
    'Nothing else changed: the edits touched only the head and the tail.',
]
ASK4 = ('are the heads short enough now, and the tail thin enough? Then which head: bare (L3-N-LB4), the open helmet '
        '(L3-N-LO1) or the closed one (L3-N-LC1)? I\'d still pick the open helmet, L3-N-LO1.')
# The bare skull, edited (prompts_col3e/lb_*, Pro): the paintings kept round 2's cone.
EDITS3 = [
    ('L3-N-LB1', 'col3e/L3-N-LB1.jpg', 'A little longer at the back than a human\'s'),
    ('L3-N-LB2', 'col3e/L3-N-LB2.jpg', 'Like a human\'s, a little larger'),
    ('L3-N-LB3', 'col3e/L3-N-LB3.jpg', 'The outline of L3-N-LO\'s helmet'),
]
NOTES3 = [
    'Both bare paintings (L3-P-LB, L3-N-LB) kept L2-N-LR\'s tall cone: the reference outweighed our rounder block-out '
    'and the words. Pro\'s edits of L3-N-LB changed only the skull: L3-N-LB1 a smooth dome a little longer at the '
    'back; L3-N-LB2 nearly human, round on top with one ridge; L3-N-LB3 the helmet\'s outline with ridges running back '
    'over the top, still alien but no longer a cone.',
    'The open helmets came out as asked: pearl armour over the top and back of the skull, cheek guards, the face '
    'showing. The crest is a raised blue fin in L3-N-LO and a flat stripe in L3-P-LO.',
    'The closed helmets: L3-N-LC has a smooth faceplate and a dark visor with cyan eyes. L3-P-LC\'s masked faceplate '
    'has violet eyes, but its right arm and thigh turned beige, so it would need a fix.',
    'The gun now hangs low behind the right hip in all six; nothing rises past the shoulders. L3-N-LC made it a slim '
    'pistol at the hip rather than the bulky gun.',
    'At 64 px the head is a few pixels. Bare, it reads grey-blue against the pearl chest; in a helmet it turns pearl '
    'like the chest, so the figure reads lighter and the alien look rests on the tail and the long limbs. The crest '
    'barely shows at that size.',
    'Everything else is L2-N-LR\'s, as asked: the skin, the suit and its colours, both hands on the sabre, the tail.',
]
ASK = ('which head? Bare (with L3-N-LB1, LB2 or LB3\'s skull), the open helmet (L3-N-LO or L3-P-LO) or the closed one '
       '(L3-N-LC)? My pick is L3-N-LO: the helmet makes it a soldier, and the face still shows the species. The bare '
       'skull, say L3-N-LB3, could then be the Psion\'s, as the hoods went to the Disciple.')
SKINS = [
    ('legionnaire_slate', 'Slate', 'a deeper slate blue-grey, mid-toned, matte and slightly leathery, with fine creases '
     'at the neck and joints and faint ridges along the brow and skull'),
    ('legionnaire_ridged', 'Ridged', 'a dusky grey-blue with hard, bony ridges along the skull, brow and cheekbones, and '
     'a fine, scale-like grain on the neck, hands and tail'),
    ('legionnaire_mottled', 'Mottled', 'a cool grey-blue mottled with darker and lighter patches like weathered stone, '
     'and a few faint glowing veins at the temples and down the neck'),
]
SHORT = {'gemini-3-pro-image': 'Pro', 'gemini-3.1-flash-image': 'Nano Banana 2'}

NOTES = [
    'All six are darker than round 1: a mid grey-blue instead of near-white, the two slates the darkest.',
    'Slate: Pro\'s (L2-P-LS) stayed almost smooth, only darker. Nano Banana 2\'s (L2-N-LS) has fine creases across '
    'the skull and the deepest tone of the six.',
    'Ridged: bony ridges over the skull and brow, and a scaled neck and tail, in both. Both came out with dark ink '
    'outlines, more illustrated than the rest; that style won\'t reach the game, whose sprites are rendered from our '
    'model. Pro\'s is the palest of the six.',
    'Mottled: patches like weathered stone. Pro (L2-P-LM) added glowing veins at the temples and down the neck, which '
    'the design allows ("some glowing veins can show"); Nano Banana 2\'s has one faint vein at the temple.',
    'The holstered gun pokes up past the right shoulder in L2-P-LS, L2-N-LS, L2-N-LR and L2-N-LM, and stands above '
    'the head in L2-P-LM, where it reads as the Slinger\'s launcher (its tell, in the design). Only L2-P-LR has it '
    'low, behind the right hip.',
    'At 64 px the skins differ only in tone: the texture doesn\'t show at game size. It matters for the concept and '
    'for the 3D model\'s material. The blue shoulder pads and chest panel stay clearly apart from the grey-blue skin.',
    'The body is new in all six: the slim, long-limbed build of the other factions\' round 2, 38.5 su to the head top '
    '(the humans 35), so a little taller than a human, as the design asks. The tail leaves the lower back and curves '
    'out behind to the right, about an arm long.',
]


def load(path):
    return Image.open(path).convert('RGB')


def head_fig(im, c, alt, box=HEAD):
    w, h = (box[2] - box[0]) * 2, (box[3] - box[1]) * 2
    src = uri(im.crop(box).resize((w, h), Image.LANCZOS), 'JPEG')
    return f'''<figure class="head"><div class="shot"><img class="big" src="{src}" alt="{alt}" width="{w}" height="{h}"><span class="code">{c}</span></div></figure>'''


def step_fig(im, c, label, box=(240, 40, 800, 680), w=280):
    """One step of an edit chain: the whole figure, small, with its code and what the step changed."""
    h = round(w * (box[3] - box[1]) / (box[2] - box[0]))
    src = uri(im.crop(box).resize((w, h), Image.LANCZOS), 'JPEG')
    return (f'<figure class="head"><div class="shot"><img class="big" src="{src}" alt="{c}: {label}" width="{w}" '
            f'height="{h}"><span class="code">{c}</span></div><figcaption class="steplabel">{label}</figcaption></figure>')


def lineup(items, label):
    """items: [(code, image, name)]: one 64 px tile each, enlarged, and at true size."""
    strip = Image.new('RGB', (PX * len(items), PX))
    for i, (_c, im, _n) in enumerate(items):
        strip.paste(tile(im, PX), (i * PX, 0))
    names = ', '.join(n for _c, _i, n in items)
    spans = ''.join(f'<span>{n}<code>{c}</code></span>' for c, _i, n in items)
    src = uri(strip)
    return f'''<figure class="lineup" style="--n: {len(items)}">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{label} at 64 px per tile, enlarged: {names}" width="{PX * len(items)}" height="{PX}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{label} at true size on a 1920 px wide screen: {names}" width="{round(PX * len(items) * TRUE)}" height="{round(PX * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def main(out):
    r1 = {m: painting(out, 'r1', m, 'legionnaire') for m, _l in MODELS}
    r2 = {(m, k): painting(out, ROUND, m, k) for m, _l in MODELS for k, *_r in SKINS}
    # The heads: before (round 1), then the three skins; one row per model.
    heads = []
    for m, label in MODELS:
        row = [head_fig(r1[m], code('r1', m, 'legionnaire'), f'Round 1 by {label}: the pale, smooth head')]
        for k, name, _d in SKINS:
            row.append(head_fig(r2[(m, k)], code(ROUND, m, k), f'{name} skin by {label}, head and chest, 2x'))
        heads.append(f'<div class="headrow"><p class="rowlabel">{label}</p>{"".join(row)}</div>')
    heads = ''.join(heads)
    lineups = ''.join(lineup([(code('r1', m, 'legionnaire'), r1[m], 'Round 1')] +
                             [(code(ROUND, m, k), r2[(m, k)], name) for k, name, _d in SKINS], label)
                      for m, label in MODELS)
    notes = ''.join(f'<li>{n}</li>' for n in NOTES)
    title = 'Legionnaire (Sabre)'
    body = ''.join(card(im, lab, title, label_code=c) for im, lab, c in [
        (load(os.path.join(out, 'inputs_col2', 'legionnaire.png')), 'Round 2: our block-out', code(ROUND, None, 'legionnaire_slate')[:-2] + 'LE'),
        (r1['gemini-3-pro-image'], 'Round 1: Pro', code('r1', 'gemini-3-pro-image', 'legionnaire')),
        (r1['gemini-3.1-flash-image'], 'Round 1: Nano Banana 2', code('r1', 'gemini-3.1-flash-image', 'legionnaire')),
    ])
    bands = []
    for k, name, desc in SKINS:
        cards = ''.join(card(r2[(m, k)], label, f'{title}, {name.lower()} skin', label_code=code(ROUND, m, k))
                        for m, label in MODELS)
        bands.append(f'''<section class="unit" aria-labelledby="u-{k}">
  <div class="unithead"><h3 id="u-{k}">{name}</h3><span class="size">{code(ROUND, 'gemini-3-pro-image', k)} · {code(ROUND, 'gemini-3.1-flash-image', k)}</span></div>
  <p class="desc">The skin asked for: {desc}.</p>
  <div class="duo">{cards}</div>
</section>''')
    # Round 3: the heads (block-out, then one row per model), the strips, one band per head.
    blk3 = {k: load(os.path.join(out, 'inputs_col3', f'{k}.png')) for k, *_r in HEADS3}
    r3 = {(m, k): painting(out, ROUND3, m, k) for m, _l in MODELS for k, *_r in HEADS3}
    rows3 = [('Our block-out', [head_fig(blk3[k], code(ROUND3, None, k), f'{n}: our block-out, head and chest, 2x', HEAD3)
                                for k, n, _d in HEADS3])]
    for m, label in MODELS:
        rows3.append((label, [head_fig(r3[(m, k)], code(ROUND3, m, k), f'{n} by {label}, head and chest, 2x', HEAD3)
                              for k, n, _d in HEADS3]))
    heads3 = ''.join(f'<div class="headrow three"><p class="rowlabel">{lab}</p>{"".join(figs)}</div>' for lab, figs in rows3)
    lr = painting(out, ROUND, 'gemini-3.1-flash-image', 'legionnaire_ridged')
    lineups3 = ''.join(lineup([('L2-N-LR', lr, 'Round 2')] +
                              [(code(ROUND3, m, k), r3[(m, k)], n) for k, n, _d in HEADS3], label)
                       for m, label in MODELS)
    ref = shot(uri(load(os.path.join(out, 'col3_ref_lr.jpg')).resize((345, 435), Image.LANCZOS), 'JPEG'),
               'The look reference, L2-N-LR: round 2\'s ridged skin by Nano Banana 2, the whole figure', 345, 'L2-N-LR')
    notes3 = ''.join(f'<li>{n}</li>' for n in NOTES3)
    ed = [(c, load(os.path.join(out, f)), lab) for c, f, lab in EDITS3]
    edit_heads = ''.join([head_fig(r3[('gemini-3.1-flash-image', 'legionnaire_bare')], 'L3-N-LB',
                                   'L3-N-LB before the edits: the tall cone', HEAD3)] +
                         [head_fig(im, c, f'{c}: {lab}, head and chest, 2x', HEAD3) for c, im, lab in ed])
    edit_cards = ''.join(card(im, lab, f'{title}, bare', label_code=c) for c, im, lab in ed)
    bands3 = []
    for k, name, desc in HEADS3:
        cards = [card(blk3[k], 'Our block-out', f'{title}, {name.lower()}', label_code=code(ROUND3, None, k))]
        cards += [card(r3[(m, k)], label, f'{title}, {name.lower()}', label_code=code(ROUND3, m, k)) for m, label in MODELS]
        bands3.append(f'''<section class="unit" aria-labelledby="u-{k}">
  <div class="unithead"><h3 id="u-{k}">{name}</h3><span class="size">{' · '.join(code(ROUND3, m, k) for m, _l in MODELS)}</span></div>
  <p class="desc">{desc}</p>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    rows4, strips4, bands4 = [], [], []
    for head, bc, bf, bk, eds in EDITS4:
        before = load(os.path.join(out, bf))
        ims = [(c, load(os.path.join(out, f)), lab) for c, f, lab in eds]
        blk = load(os.path.join(out, 'inputs_col4', f'{bk}.png'))
        figs = [head_fig(before, bc, f'{head}, before: {bc}', HEAD3)]
        figs += [head_fig(im, c, f'{head}, {lab.lower()}: {c}, head and chest, 2x', HEAD3) for c, im, lab in ims]
        figs.append(head_fig(blk, code('col4', None, bk), f'{head}: round 4\'s block-out, the target', HEAD3))
        rows4.append(f'<div class="headrow"><p class="rowlabel">{head}</p>{"".join(figs)}</div>')
        strips4.append(lineup([(bc, before, 'Before')] + [(c, im, lab) for c, im, lab in ims], head))
        cards = [card(before, f'Before: {bc}', f'{title}, {head.lower()}', label_code=bc)]
        cards += [card(im, lab, f'{title}, {head.lower()}', label_code=c) for c, im, lab in ims]
        bands4.append(f'''<section class="unit" aria-labelledby="u4-{bk}">
  <div class="unithead"><h3 id="u4-{bk}">{head}</h3><span class="size">{bc} → {' · '.join(c for c, _i, _l in ims)}</span></div>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    notes4 = ''.join(f'<li>{n}</li>' for n in NOTES4)
    sabre, rifle_t = 'Legionnaire (Sabre)', 'Legionnaire (Rifle)'
    pair = [(c, load(os.path.join(out, f)), lab) for c, f, lab in PAIR]
    def mine(html):  # card() tags the user's pick; round 5's tags are mine, not yet the user's
        return html.replace('>your pick<', '>my pick<')
    pair_cards = (card(pair[0][1], pair[0][2], sabre, pick=True, label_code=pair[0][0])
                  + mine(card(pair[1][1], pair[1][2], rifle_t, pick=True, label_code=pair[1][0])))
    swords = [(c, load(os.path.join(out, f)), lab) for c, f, lab in SWORDS]
    rifles = [(c, load(os.path.join(out, f)), lab) for c, f, lab in RIFLES]
    sword_cards = ''.join(card(im, f'{lab}: {c}', sabre, pick=(c == PAIR[0][0]), label_code=c) for c, im, lab in swords[1:])
    rifle_cards = ''.join(mine(card(im, f'{lab}: {c}', rifle_t, pick=(c == PAIR[1][0]), label_code=c)) for c, im, lab in rifles[1:])
    sword_figs = ''.join(head_fig(im, c, f'{c}, {lab.lower()}: the sabre and the holstered gun, 2x', BLADE)
                         for c, im, lab in swords)
    rifle_figs = ''.join(head_fig(im, c, f'{c}, {lab.lower()}: the gun in its hands and the sheathed sabre, 2x', RIFLE)
                         for c, im, lab in rifles)
    pair_lineups = (lineup([(c, im, 'Sword' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair)], 'The pair')
                    + lineup([(c, im, n) for (c, im, _lab), n in
                              zip(swords[1:] + rifles[1:], ['Smoother', 'Longer', 'Both', 'Rifle', 'Rifle, Pro', 'Rifle, edit'])],
                             'All of round 5'))
    notes5 = ''.join(f'<li>{n}</li>' for n in NOTES5)
    pair6 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in PAIR6]
    pair6_cards = ''.join(mine(card(im, lab, sabre if i == 0 else rifle_t, pick=True, label_code=c))
                          for i, (c, im, lab) in enumerate(pair6))
    swords6 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in SWORDS6]
    rifles6 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in RIFLES6]
    sword6_cards = ''.join(mine(card(im, f'{lab}: {c}', sabre, pick=(c == PAIR6[0][0]), label_code=c)) for c, im, lab in swords6[1:])
    rifle6_cards = ''.join(mine(card(im, f'{lab}: {c}', rifle_t, pick=(c == PAIR6[1][0]), label_code=c)) for c, im, lab in rifles6[1:])
    sword6_figs = ''.join(head_fig(im, c, f'{c}, {lab.lower()}: the rifle put away, 2x', HOLSTER6) for c, im, lab in swords6)
    rifle6_figs = ''.join(head_fig(im, c, f'{c}, {lab.lower()}: the rifle at the shoulder, 2x', SHOULDER6) for c, im, lab in rifles6)
    pair6_lineups = (lineup([(c, im, 'Sword' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair6)], 'The pair')
                     + lineup([(c, im, n) for (c, im, _l), n in
                               zip(swords6[1:] + rifles6[1:], ['At the hip', 'Same rifle', 'On the back', 'Rifle', 'Rifle, Pro', 'Rifle, edit'])],
                              'All of round 6'))
    notes6 = ''.join(f'<li>{n}</li>' for n in NOTES6)
    pair7 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in PAIR7]
    pair7_cards = ''.join(mine(card(im, lab, sabre if i == 0 else rifle_t, pick=True, label_code=c))
                          for i, (c, im, lab) in enumerate(pair7))
    before7 = [(c, load(os.path.join(out, f))) for c, f in BEFORE7]
    pair7_lineups = (lineup([(c, im, 'Sword' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair7)], 'The pair')
                     + lineup([(before7[0][0], before7[0][1], 'Sword, round 6'), (before7[1][0], before7[1][1], 'Rifle, round 6'),
                               (pair7[0][0], pair7[0][1], 'Sword'), (pair7[1][0], pair7[1][1], 'Rifle')],
                              'Round 6 and round 7'))
    quad = [before7[0], pair7[0][:2], before7[1], pair7[1][:2]]
    eyes7 = ''.join(head_fig(im, c, f'{c}: the visor and the eyes, 2x', EYES7) for c, im in quad)
    hips7 = ''.join(head_fig(im, c, f'{c}: the hips, with the sheathed sabre or the holstered gun, and the tail, 2x', HIPS7)
                    for c, im in quad)
    steps7 = ''.join(f'<div class="headrow"><p class="rowlabel">{row}</p>'
                     + ''.join(step_fig(load(os.path.join(out, f)), c, lab) for c, f, lab in figs) + '</div>'
                     for row, figs in STEPS7)
    notes7 = ''.join(f'<li>{n}</li>' for n in NOTES7)
    pair8 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in PAIR8]
    pair8_cards = ''.join(mine(card(im, lab, sabre if i == 0 else rifle_t, pick=True, label_code=c))
                          for i, (c, im, lab) in enumerate(pair8))
    before8 = [(c, load(os.path.join(out, f))) for c, f in BEFORE8]
    pair8_lineups = (lineup([(c, im, 'Sword' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair8)], 'The pair')
                     + lineup([(before8[0][0], before8[0][1], 'Sword, round 7'), (before8[1][0], before8[1][1], 'Rifle, round 7'),
                               (pair8[0][0], pair8[0][1], 'Sword'), (pair8[1][0], pair8[1][1], 'Rifle')],
                              'Round 7 and round 8'))
    quad8 = [before8[0], pair8[0][:2], before8[1], pair8[1][:2]]
    tails8 = ''.join(step_fig(im, c, lab, TAIL8, w=360)
                     for (c, im), lab in zip(quad8, ['Sword, round 7', 'Sword, round 8', 'Rifle, round 7', 'Rifle, round 8']))
    steps8 = ''.join(f'<div class="headrow"><p class="rowlabel">{row}</p>'
                     + ''.join(step_fig(load(os.path.join(out, f)), c, lab) for c, f, lab in figs) + '</div>'
                     for row, figs in STEPS8)
    notes8 = ''.join(f'<li>{n}</li>' for n in NOTES8)
    pair9 = [(c, load(os.path.join(out, f)), lab) for c, f, lab in PAIR9]
    pair9_cards = ''.join(card(im, lab, sabre if i == 0 else rifle_t, pick=True, label_code=c)
                          for i, (c, im, lab) in enumerate(pair9))
    pair9_lineup = lineup([(c, im, 'Sword' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair9)], 'The pair')
    gun9_figs = ''.join(head_fig(load(os.path.join(out, f)), c, f'{c}: the gun, 2x', box) for c, f, box in GUNS9)
    ref = shot(uri(load(os.path.join(out, PAIR[0][1])).crop((180, 0, 820, 760)).resize((345, 410), Image.LANCZOS), 'JPEG'),
               'Your sword form, L3-N-LC5: the whole figure', 345, 'L3-N-LC5')
    picks = [(PICK[0], load(os.path.join(out, PICK[1])), PICK[2])] + [(c, load(os.path.join(out, f)), lab) for c, f, lab in GUNFIX]
    pick_cards = ''.join(card(im, lab, title, pick=(c == PICK[0]), label_code=c) for c, im, lab in picks)
    gun_figs = ''.join(head_fig(im, c, f'{c}: the right hip and the gun, 2x', GUN) for c, im, _l in picks)
    html = f'''<title>Colonists Infantry Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* Layout: the same review sheet as the other factions' pages. The latest round on top: the ask beside its look
   reference, the heads up close (the round's question), the round at game size, notes, one band per option; the
   round before folded below. Every image carries its code. */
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
  padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)); padding-block: 24px 64px }}
main {{ max-width: 1400px; margin: 0 auto; display: grid; gap: 32px }}
h1, h2, h3 {{ font-family: var(--display); font-weight: 600; text-wrap: balance; margin: 0; letter-spacing: .01em }}
h1 {{ font-size: 1.9rem }} h2 {{ font-size: 1.5rem }} h3 {{ font-size: 1.25rem }}
p {{ margin: 0; max-width: 70ch }}
.intro {{ display: grid; gap: 10px }}
.eyebrow {{ font: 500 .78rem var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--accent) }}
.ask {{ border-left: 3px solid var(--accent); padding: 4px 0 4px 12px }}
section {{ display: grid; gap: 14px; min-width: 0 }}
.muted {{ color: var(--muted) }}
.heads {{ display: grid; gap: 12px }}
.headcols, .headrow {{ display: grid; grid-template-columns: 7rem repeat(4, minmax(0, 1fr)); gap: 10px; align-items: start }}
.headcols span {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.rowlabel {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted); align-self: center }}
.head {{ margin: 0; min-width: 0 }}
.headrow.three, .headcols.three {{ grid-template-columns: 7rem repeat(3, minmax(0, 1fr)) }}
.headrow.edits {{ grid-template-columns: repeat(4, minmax(0, 1fr)) }}
.headrow.guns {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
.steplabel {{ font: .75rem var(--mono); color: var(--muted); margin-top: 4px }}
.pick {{ font: 600 .72rem var(--mono); letter-spacing: .03em; color: var(--accent); border: 1px solid var(--accent); border-radius: 4px; padding: 0 6px; margin-left: 6px; text-transform: none }}
.card.picked {{ border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent) }}
.headcols.edits {{ grid-template-columns: repeat(4, minmax(0, 1fr)) }}
.introrow {{ display: grid; grid-template-columns: minmax(0, 1fr) 260px; gap: 16px; align-items: start }}
.introtext {{ display: grid; gap: 10px }}
.ref {{ margin: 0; display: grid; gap: 6px; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 10px }}
.ref figcaption {{ font-size: .8rem; color: var(--muted) }}
details.round {{ border-top: 1px solid var(--line); padding-top: 18px }}
details.round > summary {{ cursor: pointer; font: 600 1.25rem var(--display) }}
details.round[open] > summary {{ margin-bottom: 18px }}
details.round > div {{ display: grid; gap: 32px }}
.head img {{ border-radius: 6px }}
.lineups {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px }}
.lineups.three {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
.lineup {{ margin: 0; display: grid; gap: 6px; min-width: 0 }}
.lineup img.px {{ width: 100%; height: auto; image-rendering: pixelated; border-radius: 3px; display: block }}
.lineup img.true {{ max-width: 100%; height: auto; border-radius: 2px; display: block; margin-top: 6px }}
.truelabel {{ font: .75rem var(--mono); color: var(--muted) }}
.lineup figcaption, .card figcaption {{ font: 500 .8rem var(--mono); letter-spacing: .05em; text-transform: uppercase; color: var(--muted) }}
.names {{ display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); font: .75rem var(--mono); color: var(--muted); text-align: center }}
.names span {{ min-width: 0; overflow-wrap: anywhere }}
.names code {{ display: block; font: .68rem var(--mono); color: var(--muted) }}
ul {{ margin: 0; padding-left: 20px; display: grid; gap: 6px; max-width: 75ch }}
.unit {{ border-top: 1px solid var(--line); padding-top: 22px }}
.unithead {{ display: flex; flex-wrap: wrap; gap: 6px 12px; align-items: baseline }}
.size {{ font: .8rem var(--mono); color: var(--muted) }}
.desc {{ color: var(--muted) }}
.trio {{ display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px }}
.duo {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; max-width: 940px }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0; align-content: start }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.shot {{ position: relative }}
.code {{ position: absolute; top: 6px; left: 6px; font: 600 .72rem var(--mono); letter-spacing: .03em; color: #fff; background: rgba(12, 14, 14, .78); padding: 1px 6px; border-radius: 4px }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: end }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ border-radius: 2px; display: block }}
.small img.px {{ width: 128px; height: 128px; image-rendering: pixelated }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 860px) {{
  .trio, .duo, .lineups, .lineups.three {{ grid-template-columns: minmax(0, 1fr) }}
  .headcols {{ display: none }}
  .headrow, .headrow.three, .headrow.edits {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }}
  .headrow.guns {{ grid-template-columns: repeat(3, minmax(0, 1fr)) }}
  .introrow {{ grid-template-columns: minmax(0, 1fr) }}
  .rowlabel {{ grid-column: 1 / -1 }}
}}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · the Legionnaire, chosen</p>
    <h1>Colonists Infantry Concepts</h1>
    <div class="introrow">
      <div class="introtext">
        <p>The Legionnaire in both its forms: you chose <b>L3-N-LC28</b>, the sword form, and <b>L5-N-LG7</b>, the rifle form, on 2026-12-16. It is the base of the Colonists' look. The Slinger comes next, on its own page.</p>
        <p class="muted">Every image has a code in its corner: L3-N-LC28 is the twenty-eighth edit of L3-N-LC (Colonists round 3, Nano Banana 2, closed helmet); L5-N-LG7 is the seventh edit of round 5's painting of it holding its gun; P is Pro, B our block-out.</p>
        <p class="ask"><b>Chosen</b> on 2026-12-16. Saved as the Legionnaire's concept: <code>previews/legionnaire/concept.jpg</code> and <code>concept_rifle.jpg</code>.</p>
      </div>
      <figure class="ref">
        {ref}
        <figcaption>The look all of them follow: your sword form, L3-N-LC5</figcaption>
      </figure>
    </div>
  </div>
  <section aria-labelledby="pair9">
    <h2 id="pair9">Your pick</h2>
    <div class="duo">{pair9_cards}</div>
    <div class="headrow guns">{gun9_figs}</div>
    <p class="muted">The last change: the sword form holsters the gun the rifle form holds, snug down the thigh (L3-N-LC28, from a crop of L5-N-LG7's gun). Above, at twice the painting's size: L3-N-LC27's holster before, L3-N-LC28's, and the gun in L5-N-LG7's hands.</p>
    <div class="lineups">{pair9_lineup}</div>
  </section>
  <details class="round">
    <summary>Round 8: the tail in its earlier shape, the gun holstered as in L3-N-LC5</summary>
    <div>
      <section aria-labelledby="pair8">
        <h2 id="pair8">The pair</h2>
        <div class="duo">{pair8_cards}</div>
        <p class="muted">The sword form carries L6-N-LG's gun holstered snug at the right hip; the rifle form fires it from the shoulder, its sabre sheathed at the belt. In both, the tail starts low and arcs down to the ground.</p>
        <div class="lineups">{pair8_lineups}</div>
      </section>
      <section aria-labelledby="tails8">
        <h2 id="tails8">Up close: the tail and the holster</h2>
        <div class="headrow edits">{tails8}</div>
        <p class="muted">Round 7's pair beside this one: the hips and the whole tail.</p>
      </section>
      <section aria-labelledby="steps8">
        <h2 id="steps8">Step by step</h2>
        <div class="heads">{steps8}</div>
      </section>
      <section aria-labelledby="notes8">
        <h2 id="notes8">What I saw in round 8</h2>
        <ul>{notes8}</ul>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 7: L6-N-LG's gun, the sabre higher, the tail lower, the eyes alike</summary>
    <div>
      <section aria-labelledby="pair7">
        <h2 id="pair7">The pair</h2>
        <div class="duo">{pair7_cards}</div>
        <p class="muted">The sword form carries L6-N-LG's gun holstered at the right hip; the rifle form fires it from the shoulder, its sabre sheathed at the belt.</p>
        <div class="lineups">{pair7_lineups}</div>
      </section>
      <section aria-labelledby="close7">
        <h2 id="close7">Up close: the eyes, the sabre and the tail</h2>
        <div class="headrow edits">{eyes7}</div>
        <div class="headrow edits">{hips7}</div>
        <p class="muted">At twice the painting's size, round 6's pair beside this one: L3-N-LC11 and L3-N-LC18, then L5-N-LG1 and L5-N-LG5.</p>
      </section>
      <section aria-labelledby="steps7">
        <h2 id="steps7">Step by step</h2>
        <div class="heads">{steps7}</div>
      </section>
      <section aria-labelledby="notes7">
        <h2 id="notes7">What I saw in round 7</h2>
        <ul>{notes7}</ul>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 6: the rifle fired from the shoulder</summary>
    <div>
      <section aria-labelledby="pair6">
        <h2 id="pair6">The pair</h2>
        <div class="duo">{pair6_cards}</div>
        <p class="muted">My pick for each form: your sword form with the rifle put away at its hip, and the rifle at the shoulder with the sabre sheathed at the hip.</p>
        <div class="lineups">{pair6_lineups}</div>
      </section>
      <section aria-labelledby="rifles6">
        <h2 id="rifles6">The rifle form: fired from the shoulder</h2>
        <div class="trio">{rifle6_cards}</div>
        <div class="headrow edits">{rifle6_figs}</div>
        <p class="muted">Below, the rifle and the shoulders at twice the painting's size, after the block-out L6-B-LG.</p>
      </section>
      <section aria-labelledby="swords6">
        <h2 id="swords6">The sword form: the rifle put away</h2>
        <div class="trio">{sword6_cards}</div>
        <div class="headrow edits">{sword6_figs}</div>
        <p class="muted">Below, at twice the painting's size, after your L3-N-LC5. Pro changed only the gun.</p>
      </section>
      <section aria-labelledby="notes6">
        <h2 id="notes6">What I saw in round 6</h2>
        <ul>{notes6}</ul>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 5: the pairs, a smaller gun and the blade</summary>
    <div>
      <section aria-labelledby="pair">
        <h2 id="pair">The pair</h2>
        <div class="duo">{pair_cards}</div>
        <p class="muted">Your sword form, and my pick for the rifle form. In the sword form the gun hangs holstered at the right hip; in the rifle form the sabre hangs there instead, sheathed.</p>
        <div class="lineups">{pair_lineups}</div>
      </section>
      <section aria-labelledby="swords">
        <h2 id="swords">The sword form: the blade, and the smaller gun</h2>
        <div class="trio">{sword_cards}</div>
        <div class="headrow edits">{sword_figs}</div>
        <p class="muted">Below, the sabre and the holstered gun at twice the painting's size, after L3-N-LC1 as you picked it. Pro changed only the blade and the gun.</p>
      </section>
      <section aria-labelledby="rifles">
        <h2 id="rifles">The rifle form</h2>
        <div class="trio">{rifle_cards}</div>
        <div class="headrow edits">{rifle_figs}</div>
        <p class="muted">Below, the hands, the gun and the sheathed sabre at twice the painting's size, after the block-out they are painted over.</p>
      </section>
      <section aria-labelledby="notes5">
        <h2 id="notes5">What I saw in round 5</h2>
        <ul>{notes5}</ul>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Before: your pick, L3-N-LC1, and the bulky gun</summary>
    <div>
      <section aria-labelledby="pick">
        <h2 id="pick">Your pick, and its gun</h2>
        <div class="trio">{pick_cards}</div>
        <div class="headrow guns">{gun_figs}</div>
        <p class="muted">Above, each whole; below, its right hip at twice the painting's size. You found L3-N-LC3's gun too big.</p>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 4: shorter heads, thinner tail</summary>
    <div>
      <section aria-labelledby="heads4">
        <h2 id="heads4">Round 4: the heads, up close</h2>
        <p class="muted">Head and chest at twice the painting's size. Left to right: before, the edit by words, the edit with the outline, and the target, our block-out.</p>
        <div class="heads">
          <div class="headcols" aria-hidden="true"><span></span><span>Before</span><span>By words</span><span>With the outline</span><span>The target</span></div>
          {''.join(rows4)}
        </div>
      </section>
      <section aria-labelledby="lineup4">
        <h2 id="lineup4">Round 4 at game size</h2>
        <p class="muted">One tile each at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across).</p>
        <div class="lineups three">{''.join(strips4)}</div>
      </section>
      <section aria-labelledby="notes4">
        <h2 id="notes4">What I saw in round 4</h2>
        <ul>{notes4}</ul>
      </section>
      {''.join(bands4)}
    </div>
  </details>
  <details class="round">
    <summary>Round 3: bare, open helmet, closed helmet</summary>
    <div>
      <section aria-labelledby="skull">
        <h2 id="skull">Round 3: the bare skull, edited</h2>
        <p class="muted">Both bare paintings kept round 2's tall cone, so I edited L3-N-LB's skull with Pro, three ways. Head and chest at twice the painting's size.</p>
        <div class="heads">
          <div class="headcols edits" aria-hidden="true"><span>Before</span>{''.join(f'<span>{lab}</span>' for _c, _f, lab in EDITS3)}</div>
          <div class="headrow edits">{edit_heads}</div>
        </div>
        <div class="trio">{edit_cards}</div>
      </section>
      <section aria-labelledby="heads">
        <h2 id="heads">Round 3: the heads, up close</h2>
        <p class="muted">Head and chest at twice the painting's size: what we asked for (our block-out), then each model's painting.</p>
        <div class="heads">
          <div class="headcols three" aria-hidden="true"><span></span>{''.join(f'<span>{n}</span>' for _k, n, _d in HEADS3)}</div>
          {heads3}
        </div>
      </section>
      <section aria-labelledby="lineup">
        <h2 id="lineup">Round 3 at game size</h2>
        <p class="muted">One tile each at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across). First, L2-N-LR for comparison.</p>
        <div class="lineups">{lineups3}</div>
      </section>
      <section aria-labelledby="notes">
        <h2 id="notes">What I saw in round 3</h2>
        <ul>{notes3}</ul>
      </section>
      {''.join(bands3)}
    </div>
  </details>
  <details class="round">
    <summary>Round 2: three skins (L2-N-LR came closest)</summary>
    <div>
    <section aria-labelledby="heads2">
      <h2 id="heads2">Round 2: the heads, up close</h2>
      <p class="muted">Head and chest at twice the painting's size. Left, round 1 for comparison.</p>
      <div class="heads">
        <div class="headcols" aria-hidden="true"><span></span><span>Round 1</span>{''.join(f'<span>{n}</span>' for _k, n, _d in SKINS)}</div>
        {heads}
      </div>
    </section>
    <section aria-labelledby="lineup2">
      <h2 id="lineup2">Round 2 at game size</h2>
      <p class="muted">One tile each at 64 px per tile, enlarged to inspect; under each strip, the same at true size, as a 1920 px wide screen shows them (28 tiles across).</p>
      <div class="lineups">{lineups}</div>
    </section>
    <section aria-labelledby="notes2">
      <h2 id="notes2">What I saw in round 2</h2>
      <ul>{notes}</ul>
    </section>
    <section class="unit" aria-labelledby="body">
      <div class="unithead"><h3 id="body">The new body, beside round 1</h3><span class="size">38.5 su to the head top · ⌀41 su footprint</span></div>
      <p class="desc">Round 2's block-out: the dark violet bodysuit with pearl plates over the chest, thighs, shins and forearms; blue shoulder pads and chest panel; the sabre in both hands; the gun across the back; the tail about an arm long.</p>
      <div class="trio">{body}</div>
    </section>
    {''.join(bands)}
    </div>
  </details>
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (round 9: edits <code>prompts_col9e/</code>; round 8: edits <code>prompts_col8e/</code>; round 7: edits <code>prompts_col7e/</code>; round 6: <code>figures_col6.py</code>, <code>prompts_col6/</code>, edits <code>prompts_col6e/</code>; round 5: <code>figures_col5.py</code>, <code>prompts_col5/</code>, edits <code>prompts_col5e/</code>; round 4: <code>figures_col4.py</code>, edits <code>prompts_col4e/</code>; round 3: <code>figures_col3.py</code>, <code>prompts_col3/</code>, edits <code>prompts_col3e/</code>; round 2: <code>figures_col2.py</code>, <code>prompts_col2/</code>; round 1: <code>figures.py</code>). Sizes are placeholders until the design settles them. Round 1, all four factions: <a href="https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN">Infantry Concepts</a>. The other factions: <a href="https://claude.ai/artifact/VjgTRCjiHipn39d9gQ3gfi">GDO</a>, <a href="https://claude.ai/artifact/PDSzXNmkcWt2hF8XNZaekk">Syndicate</a>, <a href="https://claude.ai/artifact/D74YSsBcrp9bfHT7zy6E3N">Cults</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'colonists_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])

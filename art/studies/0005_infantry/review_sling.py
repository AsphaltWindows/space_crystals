"""Study 0005 Colonists review page: the Slinger, as a pair (missile form and rifle form).

Round 15 (normalize_col15.py, edits prompts_col15e/), on top: the user, on the Legionnaire and Slinger side by
side: the Legionnaire's eye glow and leg plating for the Slinger, and one launcher handle in both forms.
Round 14 (grip_col14.py, edits prompts_col14e/), on top: the user, on round 13's pair: the grips differ in colour
and in distance from the band; the upright one's dark grip and slimmer barrels liked. The raised painting edited by
Nano Banana 2 (grip dark, barrels slimmer), the upright one's grip moved down the barrels by hand.
Round 13 (figures_col13.py, composite_col13.py, edits prompts_col12n/ bt, bg, bw, fg, fw and prompts_col13e/ pr),
on top: the cage chosen; the band just behind the mouths; the launcher bt_1's size, its cage behind the back when
stowed, the grip a fixed distance behind the mouths. The upright launcher is our render set into L5-N-LG23 and
repainted by Nano Banana 2, as the image models kept moving it to the gun shoulder.
Round 12 (figures_col12.py, edits prompts_col12e/ by Pro and prompts_col12n/ by Nano Banana 2), on top: the user, on
round 11: "a bit more interesting geometrically than just a cylinder. Maybe there's the launch portion and the
anti-matter generation portion". Three generators (orb, ring, cage) under one launch section of three barrels, each
as a pair. Pro's daily quota ran out mid-round, so the fixes are Nano Banana 2 edits.
Round 11 (figures_col11.py, edits prompts_col11e/), on top: the user, on round 10: "less boxy" ("Right now it looks like a
giant boombox"); "when holding the gun it should be just pointing up with a handle up near that shoulder, then when
being used the slinger can pull on the handle allowing him to position and aim the launcher". Round 10's pair edited:
a slim round tube on a hinge behind the left shoulder, upright with the gun, swung forward by its handle to fire. Its
paintings sit 96 px lower in the frame (render.py --lift 8), for the upright tube's headroom.
Round 10 (figures_col10.py, prompts_col10/, edits prompts_col10e/), folded: the Slinger's two forms painted over our
block-outs with the Legionnaire's chosen concept as the look reference (L3-N-LC28 for the missile form, which holsters
the gun the same way; L5-N-LG7 for the rifle form, which holds it the same way), and the rifle form also edited
straight from L5-N-LG7 by adding the launcher and taking the sabre away.

python3 review_sling.py OUT_DIR   (OUT_DIR holds col12f/, inputs_col12/, col11e/, inputs_col11/, col10e/, inputs_col10/ and the
Legionnaire's col8e/, col9e/;
writes OUT_DIR/colonists_slinger.html)
"""
import os
import sys

from PIL import Image

from review_col import head_fig, lineup, load, step_fig
from review_r2 import card, shot
from review import uri

HERE = os.path.dirname(os.path.abspath(__file__))

# Round 15: the user, 2026-12-16, on the side-by-side page (sheet_colonists.py): "Can we give the slinger legionnaire's
# eye glow and normalize their leg platings", then "Also the missile launcher handle for the slinger".
F15 = lambda c: f'col15f/{c}.jpg'
PAIR15 = [('L10-P-SM30', 'Raised: L10-P-SM30'), ('L5-N-LG52', 'Upright: L5-N-LG52')]
RAISED15 = [('L10-P-SM24', 'col14f/L10-P-SM24.jpg', 'Before: pale cyan eyes'),
            ('L10-P-SM27', F15('L10-P-SM27'), 'NB2: blue eyes, but plated legs'),
            ('L10-P-SM28', F15('L10-P-SM28'), 'A second sample: reframed'),
            ('L10-P-SM29', F15('L10-P-SM29'), 'A third: blue eyes, legs kept'),
            ('L10-P-SM30', F15('L10-P-SM30'), 'Its visor toned to the Legionnaire\'s')]
UPRIGHT15 = [('L5-N-LG44', 'col14f/L5-N-LG44.jpg', 'Before: the arm-and-bar grip'),
             ('L5-N-LG45', F15('L5-N-LG45'), 'NB2: the raised grip\'s shape'),
             ('L5-N-LG46', F15('L5-N-LG46'), 'A second sample, the simplest'),
             ('L5-N-LG47', F15('L5-N-LG47'), 'A third'),
             ('L5-N-LG48', F15('L5-N-LG48'), 'LG46: handle up 22 px; LG7\'s legs and eyes'),
             ('L5-N-LG49', F15('L5-N-LG49'), 'NB2: the left thigh'),
             ('L5-N-LG50', F15('L5-N-LG50'), 'A second sample'),
             ('L5-N-LG51', F15('L5-N-LG51'), 'A third'),
             ('L5-N-LG52', F15('L5-N-LG52'), 'LG48 with LG50\'s left thigh')]
NOTES15 = [
    '<b>The eyes</b> now glow as the Legionnaire\'s do: soft blue eyes in a dark slate visor, where the Slinger\'s were '
    'large and pale cyan. The upright one has the Legionnaire (Rifle)\'s own visor: that painting is LG7 moved down '
    'the frame, so its pixels still lie over LG7\'s and could be copied in. On the raised one Nano Banana 2 painted '
    'the eyes (SM29), and I toned its visor from royal blue to the Legionnaire\'s slate (SM30).',
    '<b>The legs</b> now have the Legionnaire\'s plating: dark suit, a narrow pale plate down the front of each thigh '
    'and a pale strip down each shin. The upright one had large pale thigh plates; its legs are now copied from '
    'LG7. The exception is the left thigh, where LG7\'s sheathed sabre lies, so Nano Banana 2 repainted that one to '
    'match (LG50). The raised one\'s legs already matched; the edit kept them.',
    '<b>The handle</b> is one shape in both forms: a short dark rail along the barrels with a handle standing out '
    'from it. Raised, his hand holds that handle under the barrels. Stowed, it stands out to the front, at the same '
    'distance behind the band. The upright one took the raised one\'s shape from Nano Banana 2 (LG46), and I moved '
    'the handle up 22 px to the hand\'s distance (LG48).',
]
ASK15 = 'is this pair the Slinger? If so, I\'ll record it as approved and save it as the concept.'

# Round 14: the user, 2026-12-16, on the pair L10-P-SM19 + L5-N-LG43: "The handles are a different color and somewhat
# differently distances from the player color band. Otherwise its very good. I like the dark handle. And the slightly
# thinner launcher barrels on the model where he's holding the rifle with the barrels vertical and the dark handle. Also
# the guy himself looks a bit different in the two but it's not a huge issue".
F14 = lambda c: f'col14f/{c}.jpg'
PAIR14 = [('L10-P-SM24', 'Raised: L10-P-SM24'), ('L5-N-LG44', 'Upright: L5-N-LG44')]
RAISED14 = [('L10-P-SM19', 'col13f/L10-P-SM19.jpg', 'Before: pale grip, thick barrels'),
            ('L10-P-SM20', F14('L10-P-SM20'), 'NB2: grip dark, barrels slimmer'),
            ('L10-P-SM21', F14('L10-P-SM21'), 'A second sample'),
            ('L10-P-SM22', F14('L10-P-SM22'), 'A third'),
            ('L10-P-SM23', F14('L10-P-SM23'), 'SM21, barrels slimmer still'),
            ('L10-P-SM24', F14('L10-P-SM24'), 'A second sample'),
            ('L10-P-SM25', F14('L10-P-SM25'), "SM19, the upright grip's shape"),
            ('L10-P-SM26', F14('L10-P-SM26'), 'A second sample: the bar dangles')]
UPRIGHT14 = [('L5-N-LG43', 'col13f/L5-N-LG43.jpg', 'Before: the grip right under the band'),
             ('L5-N-LG44', F14('L5-N-LG44'), 'The grip moved 13 px down, by hand')]
NOTES14 = [
    '<b>The grip is dark on both</b>, the gunmetal of the upright one you liked and of his gun. On the raised painting '
    'Nano Banana 2 repainted it (L10-P-SM21).',
    '<b>The grip is the same distance behind the band.</b> On the raised painting his hand grips about 1.9 times as '
    'far behind the mouths as the band\'s middle; the upright grip sat right under the band, about 1.6 times. I moved '
    'the upright grip 13 px (about 0.8 su) down the barrels by hand, so nothing else in that painting changed '
    '(L5-N-LG44). Above, both launchers stand upright side by side to compare.',
    '<b>The barrels are as slim as the upright ones</b>, about 1.2 su across where they were 1.5. It took a second '
    'pass (L10-P-SM24); the first only slimmed them a little.',
    '<b>Still different: the grip\'s shape.</b> Upright, it is an arm out from the barrels with a short bar along them. '
    'Raised, he holds a short handle that hangs below them. Asked for the upright shape, the image model left the bar '
    'dangling past his hand (L10-P-SM25, SM26). The 3D model will have one grip for both forms: the upright one\'s, with '
    'his hand on its bar.',
    '<b>The figure</b> differs a little because the two paintings started apart: round 10\'s Pro painting and your '
    'Legionnaire (Rifle). In the game both forms are rendered from one model, so they will match exactly.',
]
ASK14 = 'is this pair the Slinger? If so, I\'ll record it as approved and save it as the concept.'

# Round 13: the user, 2026-12-16: "I like the cage. The orb looks like it would be rather uncomfortable"; on the pair
# SM13 + LG23: "The two corresponding versions don't seem to match with respect to where the player color ring is" and
# "I like the one on the right" (the band just behind the mouths); "I think it should be the bigger one with the cage
# behind his back"; "The antimatter cage and launcher are behind his left shoulder so it's ok if we only see the barrel
# sticking out with a grip"; "It should be bt_1 sized"; "The grip should stay a constant distance from the end of the
# barrel though".
F13 = lambda c: f'col13f/{c}.jpg'
PAIR13 = [('L10-P-SM19', 'Raised: L10-P-SM19'), ('L5-N-LG43', 'Upright: L5-N-LG43')]
BLOCKS13 = [('L13-B-SM', 'inputs_col13/slinger_missile13.png', 'Block-out, raised'),
            ('L13-B-SR', 'inputs_col13/slinger_rifle13.png', 'Block-out, upright')]
TRIES13 = [('L5-N-LG32', 'NB2, with the block-out'), ('L5-N-LG33', 'A second sample'),
           ('L5-N-LG34', 'NB2, in words'), ('L5-N-LG35', 'A second sample'),
           ('L5-N-LG36', 'NB2, painting mirrored'), ('L5-N-LG37', 'A second sample'),
           ('L5-N-LG38', 'Mirrored, in words'), ('L5-N-LG39', 'A second sample')]
OURS13 = [('L5-N-LG23', 'col12f/L5-N-LG23.jpg', 'Before: the small launcher'),
          ('L5-N-LG40', F13('L5-N-LG40'), 'Our render set in behind the shoulder'),
          ('L5-N-LG41', F13('L5-N-LG41'), 'NB2 repaints its surface'),
          ('L5-N-LG42', F13('L5-N-LG42'), 'A second sample'),
          ('L5-N-LG43', F13('L5-N-LG43'), 'A third: darkest mouths')]
RAISED13 = [('L10-P-SM13', 'col12f/L10-P-SM13.jpg', 'Before: band mid-barrel, pale tail'),
            ('L10-P-SM19', F13('L10-P-SM19'), 'Band moved, tail as SM6\'s')]
NOTES13 = [
    '<b>One launcher, two positions.</b> It is the raised one\'s size: about 18 su long, the cage a third of it. The '
    'blue band and the grip sit at fixed distances behind the mouths, about 3 and 4 su. Stowed, it stands behind the '
    'left shoulder with the cage hidden behind the back, so you see the barrels, the band near their top, and the grip.',
    '<b>Raised</b> (L10-P-SM19): the band moved up to just behind the mouths. The tail is back to the Legionnaire\'s, '
    'grey-blue, grained and curving; round 12\'s edit had made it pale and straight (SM13).',
    '<b>Upright</b> (L5-N-LG43): asked to make it big, both image models moved it to the gun shoulder, all eight '
    'times, even on a mirrored painting (L5-N-LG32 to LG39). So I modelled the launcher in Blender at bt_1\'s size, '
    'rendered it alone and set it behind the painted head and shoulder (LG40). Then Nano Banana 2 repainted only its '
    'surface to match the painting, which kept it in place (LG41 to LG43).',
    '<b>At game size</b> the stowed launcher is a tall pale pole with a blue dot over the left shoulder, which the '
    'Legionnaire (Rifle) lacks. Raised, it lies across the shoulders with violet at both ends.',
]
ASK13 = 'is this pair the Slinger? If so, I\'ll record it as approved and save it as the concept.'

# Round 12: the user, 2026-12-16, on round 11's pair: "I think we can make it a bit more interesting geometrically than
# just a cylinder. Maybe there's the launch portion and the anti-matter generation portion"
GENS12 = [  # generator, name, its pair (missile, rifle), one line
    ('orb', 'The orb', ('L10-P-SM15', 'L5-N-LG29'), 'a pearl sphere with a violet band round its middle'),
    ('ring', 'The ring', ('L10-P-SM17', 'L5-N-LG30'), 'a pearl ring round the launcher, its inner edge glowing'),
    ('cage', 'The cage', ('L10-P-SM13', 'L5-N-LG23'), 'four pearl ribs round a glowing violet core'),
]
MY12 = 'cage'
F12 = lambda c: f'col12f/{c}.jpg'
BLOCKS12 = [(f'L12-B-S{f}{g[0]}', f'inputs_col12/slinger_{"missile" if f == "M" else "rifle"}12{g[0]}.png',
             f'{g.title()}, {"raised" if f == "M" else "upright"}') for g in ('orb', 'ring', 'cage') for f in ('M', 'R')]
ALL12 = [  # row label, [(code, label)]
    ('Orb, raised', [('L10-P-SM7', 'Pro: four barrels'), ('L10-P-SM8', 'Pro: three barrels, a big orb'),
                     ('L10-P-SM15', 'SM8, orb made smaller'), ('L10-P-SM16', 'A second sample')]),
    ('Orb, upright', [('L5-N-LG19', 'Pro: gun side, huge orb'), ('L5-N-LG20', 'Pro: gun side'),
                      ('L5-N-LG24', 'NB2: gun side'), ('L5-N-LG25', 'NB2: gun side'),
                      ('L5-N-LG28', 'LG23, cage to orb: a second launcher'), ('L5-N-LG29', 'LG23, cage to orb')]),
    ('Ring, raised', [('L10-P-SM9', 'Pro: three barrels, a huge ring'), ('L10-P-SM10', 'Pro: four barrels'),
                      ('L10-P-SM17', 'SM9, ring made smaller'), ('L10-P-SM18', 'A second sample')]),
    ('Ring, upright', [('L5-N-LG21', 'Pro: gun side'), ('L5-N-LG26', 'NB2: gun side'), ('L5-N-LG27', 'NB2: gun side'),
                       ('L5-N-LG30', 'LG23, cage to ring'), ('L5-N-LG31', 'LG23, cage to ring: a second launcher')]),
    ('Cage, raised', [('L10-P-SM11', 'Pro: six barrels'), ('L10-P-SM12', 'Pro: five barrels'),
                      ('L10-P-SM13', 'SM12, three barrels'), ('L10-P-SM14', 'A second sample: still five')]),
    ('Cage, upright', [('L5-N-LG22', 'Pro: a second launcher'), ('L5-N-LG23', 'Pro: in place')]),
]
LAUNCHER12 = (340, 30, 860, 550)  # the head, the shoulders and the launcher, raised or upright, in the lower frame
NOTES12 = [
    '<b>Two parts.</b> The launch section is three slim barrels bundled side by side, one for each missile of a salvo, '
    'with the blue band (player colour) near the mouths and the handle the left hand pulls. The generator sits at the '
    'hinge end and glows violet in both forms, since it is always making antimatter. The mouths glow only when it '
    'fires. (The design\'s missiles are antimatter, and their damage upgrade at the Exophysics Engine is called '
    'Antimatter Generators.)',
    '<b>The orb</b> gives the boldest outline: a ball behind the head when raised, on top of the barrels\' foot when '
    'stowed. But it sits right against the helmet, also pearl and round, so at game size the two can merge into one '
    'bigger head.',
    '<b>The ring</b> looks the most high-tech, like a small particle accelerator. Pro drew it twice the size I modelled, '
    'like a wheel (L10-P-SM9), so I shrank it (SM17). Stowed, it lies level above the head and can read as a glowing '
    'halo.',
    '<b>The cage</b> is my pick: the antimatter shows, glowing inside four ribs, and the launcher keeps the slim line '
    'you asked for in round 11. Its violet core is a small light that marks the Slinger even at game size.',
    '<b>How they were made.</b> Both forms are edits of round 11\'s pair, with new block-outs as guides. Upright, Pro '
    'and Nano Banana 2 kept moving the launcher to the gun shoulder (L5-N-LG19 to LG21, LG24 to LG27). Swapping only the '
    'generator on the one that stayed in place (LG23) worked (LG29, LG30). Raised, Pro gave four of six launchers '
    'four to six barrels, like a gatling gun; three is fixed (SM13). Pro reached its daily limit mid-round, so those '
    'fixes are Nano Banana 2 edits (NB2).',
    '<b>Still to match</b>: the stowed launcher is about half the size of the raised one, in all three. For the one you '
    'pick, I\'ll make the pair match in size and finish once Pro\'s limit resets.',
]
ASK12 = ('which generator: the orb, the ring or the cage? Or a mix, such as the cage\'s glowing core inside the orb? And '
         'do the three bundled barrels work for the launch section?')

# Round 11: the user, 2026-12-16, on round 10's pair: "Ok I like the idea but let's make it a bit less boxy, when holding
# the gun it should be just pointing up with a handle up near that shoulder, then when being used the slinger can pull
# on hte handle allowing him to position and aim the launchre. Right now it looks like a giant boombox."
SHIFT = 96  # round 11's paintings and block-outs sit this much lower in the frame
PAIR11 = [('L10-P-SM6', 'col11e/L10-P-SM6.jpg', 'Missile form: L10-P-SM6'), ('L5-N-LG18', 'col11e/L5-N-LG18.jpg', 'Rifle form: L5-N-LG18')]
BLOCKS11 = [('L11-B-SM', 'inputs_col11/slinger_missile11.png', 'Our block-out'), ('L11-B-SR', 'inputs_col11/slinger_rifle11.png', 'Our block-out')]
MISSILES11 = [('L10-P-SM5', 'col11e/L10-P-SM5.jpg', 'Held level'), ('L10-P-SM6', 'col11e/L10-P-SM6.jpg', 'Aimed up')]
RIFLES11 = [('L5-N-LG11', 'col11e/L5-N-LG11.jpg', 'Upright, faceted'), ('L5-N-LG12', 'col11e/L5-N-LG12.jpg', 'A second sample'),
            ('L5-N-LG17', 'col11e/L5-N-LG17.jpg', 'Made round'), ('L5-N-LG18', 'col11e/L5-N-LG18.jpg', 'A second sample')]
BOX11 = (200, 60, 840, 760)        # the whole figure, upright launcher included
LAUNCHER11 = (380, 60, 800, 480)  # the head, the shoulders and the launcher, in round 11's lower frame
NOTES11 = [
    '<b>The launcher</b> is now a slim, round tube in the armour\'s pearl, with the blue band (player colour) near its '
    'mouths and three tube mouths, one for each missile of a salvo. It sits on a small hinge behind the left shoulder, '
    'with a short dark handle standing out from its front.',
    '<b>With the gun</b> (L5-N-LG18) it is stowed pointing straight up, its handle up by the shoulder beside the head. '
    'From above, a pale tube stands over the left shoulder, which the Legionnaire has not.',
    '<b>In the missile form</b> (L10-P-SM6) the Slinger has pulled the handle: the launcher has swung forward over the '
    'shoulder and aims up at the sky, the left hand on the handle, its three mouths glowing violet. The gun stays '
    'holstered at the right hip.',
    'Both are edits of round 10\'s pair, with new block-outs as the guides for the launcher. The first upright tube had '
    'flat facets (L5-N-LG11). Given a crop of the missile form\'s tube to match, Pro twice moved it to the gun side '
    '(L5-N-LG13 to LG16). Asked in words only to make it round, it kept it in place (L5-N-LG17, LG18). The upright tube '
    'is still a shade slimmer and greyer than the raised one; I\'ll match them exactly once you\'re happy with the idea.',
    'Standing up, the tube reaches above the head and past the top of our usual frame, so this round\'s paintings sit a '
    'little lower in the frame. The game sprite isn\'t limited to its tile, so this changes nothing there.',
]
ASK11 = ('is this how you pictured it: the tube standing up while it holds the gun, and swung forward by its handle to '
         'aim? And is this pair the Slinger?')

# Round 10: the user, 2026-12-16, on the Legionnaire's pair: "Otherwise this is good and we can move onto the slinger".
LEGION = [('L3-N-LC28', 'col9e/L3-N-LC28.jpg', 'Legionnaire (Sabre)'), ('L5-N-LG7', 'col8e/L5-N-LG7.jpg', 'Legionnaire (Rifle)')]
BLOCKS = [('L10-B-SM', 'inputs_col10/slinger_missile10.png', 'Missile form'), ('L10-B-SR', 'inputs_col10/slinger_rifle10.png', 'Rifle form')]
PAIR10 = [('L10-P-SM3', 'col10e/L10-P-SM3.jpg', 'Missile form: L10-P-SM3'), ('L5-N-LG10', 'col10e/L5-N-LG10.jpg', 'Rifle form: L5-N-LG10')]
MISSILES10 = [('L10-N-SM', 'col10e/L10-N-SM.jpg', 'Nano Banana 2 over it'), ('L10-P-SM', 'col10e/L10-P-SM.jpg', 'Pro over it'),
              ('L10-P-SM1', 'col10e/L10-P-SM1.jpg', 'The rifle form\'s launcher'),
              ('L10-P-SM3', 'col10e/L10-P-SM3.jpg', 'The Legionnaire\'s colours')]
RIFLES10 = [('L10-N-SR', 'col10e/L10-N-SR.jpg', 'Nano Banana 2 over it'),
            ('L5-N-LG9', 'col10e/L5-N-LG9.jpg', 'L5-N-LG7, launcher added'),
            ('L5-N-LG10', 'col10e/L5-N-LG10.jpg', 'A second sample')]
LAUNCHER = (380, 20, 800, 440)  # the head, the shoulders and the launcher
NOTES10 = [
    '<b>The launcher</b> is a boxy pod in the armour\'s pearl-grey, with a blue band (player colour) and three tube '
    'mouths, one for each missile of a salvo. It sits on the left shoulder, away from the gun hand, sticks out past '
    'the shoulder behind and in front, and rises above the head. So even at game size the Slinger\'s outline has a '
    'block over one shoulder, which the Legionnaire\'s has not.',
    '<b>The two forms</b> differ in their hands and in the launcher\'s glow. In the missile form the gun is holstered '
    'at the right hip, as the Legionnaire\'s sword form holsters it; the left hand steadies the launcher, and its '
    'three mouths glow violet. In the rifle form the gun is at the shoulder, held as the Legionnaire (Rifle) holds '
    'it, and the mouths are dark.',
    '<b>The rifle form</b> is your Legionnaire (Rifle), L5-N-LG7, with the launcher added and the sabre taken away '
    '(L5-N-LG10), so the armour and the gun are exactly the Legionnaire\'s. <b>The missile form</b> was painted over '
    'our block-out (L10-P-SM). Then it got the rifle form\'s launcher, with three tubes instead of four (L10-P-SM1), '
    'and the Legionnaire\'s cooler armour and softer eyes (L10-P-SM3).',
    'My block-out tilted the launcher steeply up at the sky in the missile form and lowered it in the rifle form. '
    'The paintings kept both at about the same moderate angle. If the angle should tell the forms apart too, I can '
    'raise it in the missile form.',
    'Over the block-out, Nano Banana 2 made the rifle form\'s gun smaller and held it lower (L10-N-SR), and Pro '
    'returned no image. The edit of L5-N-LG7 is the closer match. Of the edits not shown, L10-P-SM2 lowered the '
    'launcher flat onto the head, and L10-P-SM4 put out its glow.',
]
ASK10 = ('is this pair the Slinger? If not, what should change: the launcher\'s shape or size, its angle, or the '
         'missile form\'s raised hand?')


def css():
    """The Colonists page's stylesheet, so the two pages look alike."""
    src = open(os.path.join(HERE, 'review_col.py')).read()
    return src[src.index('<style>'):src.index('</style>') + 8].replace('{{', '{').replace('}}', '}')


def main(out):
    L = lambda f: load(os.path.join(out, f))
    missile_t, rifle_t = 'Slinger (Missile)', 'Slinger (Rifle)'
    title = lambda c: missile_t if c in {m[0] for m in MISSILES10} or c.endswith('-SM') else rifle_t
    mine = lambda h: h.replace('>your pick<', '>my pick<')
    pair = [(c, L(f), lab) for c, f, lab in PAIR10]
    pair_cards = ''.join(mine(card(im, lab, title(c), pick=True, label_code=c)) for c, im, lab in pair)
    legion = [(c, L(f), lab) for c, f, lab in LEGION]
    pair_lineups = (lineup([(c, im, 'Missile' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair)], 'The Slinger')
                    + lineup([(legion[0][0], legion[0][1], 'Legionnaire, sabre'), (legion[1][0], legion[1][1], 'Legionnaire, rifle'),
                              (pair[0][0], pair[0][1], 'Slinger, missile'), (pair[1][0], pair[1][1], 'Slinger, rifle')],
                             'Beside the Legionnaire'))
    quad = [legion[1][:2], pair[1][:2], legion[0][:2], pair[0][:2]]
    close = ''.join(step_fig(im, c, lab, LAUNCHER, w=360) for (c, im), lab in
                    zip(quad, ['Legionnaire, rifle', 'Slinger, rifle', 'Legionnaire, sabre', 'Slinger, missile']))
    pick_codes = {c for c, _f, _l in PAIR10}
    rows = []
    for row, items in (('Missile form', BLOCKS[:1] + MISSILES10), ('Rifle form', BLOCKS[1:] + RIFLES10)):
        rows.append(f'<div class="headrow wide"><p class="rowlabel">{row}</p>'
                    + ''.join(step_fig(L(f), c, lab + (' · my pick' if c in pick_codes else '')) for c, f, lab in items)
                    + '</div>')
    others = ''.join(rows)
    notes = ''.join(f'<li>{n}</li>' for n in NOTES10)
    def unshift(im):  # round 11's frame back to the usual one, for 64 px tiles beside the others
        w, h = im.size
        out = im.crop((0, SHIFT, w, h))
        pad = im.crop((0, h - SHIFT, w, h))
        canvas = im.copy()
        canvas.paste(out, (0, 0))
        canvas.paste(pad, (0, h - SHIFT))
        return canvas
    pair11 = [(c, L(f), lab) for c, f, lab in PAIR11]
    pair11_cards = ''.join(mine(card(im, lab, title(c) if i == 0 else rifle_t, pick=True, label_code=c))
                           for i, (c, im, lab) in enumerate(pair11))
    pair11_lineups = (lineup([(c, im, 'Missile' if i == 0 else 'Rifle') for i, (c, im, _l) in enumerate(pair11)], 'The Slinger')
                      + lineup([(legion[0][0], legion[0][1], 'Legionnaire, sabre'), (legion[1][0], legion[1][1], 'Legionnaire, rifle'),
                                (pair11[0][0], unshift(pair11[0][1]), 'Slinger, missile'), (pair11[1][0], unshift(pair11[1][1]), 'Slinger, rifle')],
                               'Beside the Legionnaire'))
    close11 = ''.join(step_fig(im, c, lab, box, w=360) for c, im, lab, box in
                      ((pair[0][0], pair[0][1], 'Missile, round 10', LAUNCHER), (pair11[0][0], pair11[0][1], 'Missile, round 11', LAUNCHER11),
                       (pair[1][0], pair[1][1], 'Rifle, round 10', LAUNCHER), (pair11[1][0], pair11[1][1], 'Rifle, round 11', LAUNCHER11)))
    pick11 = {c for c, _f, _l in PAIR11}
    rows11 = []
    for row, items in (('Missile form', BLOCKS11[:1] + MISSILES11), ('Rifle form', BLOCKS11[1:] + RIFLES11)):
        rows11.append(f'<div class="headrow wide"><p class="rowlabel">{row}</p>'
                      + ''.join(step_fig(L(f), c, lab + (' · my pick' if c in pick11 else ''), BOX11) for c, f, lab in items)
                      + '</div>')
    others11 = ''.join(rows11)
    notes11 = ''.join(f'<li>{n}</li>' for n in NOTES11)
    # Round 12: three generators, each as a pair.
    r12 = {g: (L(F12(m)), L(F12(r))) for g, _n, (m, r), _d in GENS12}
    pair12 = ''
    for g, name, (m, r), desc in GENS12:
        tag = g == MY12
        cards = (mine(card(r12[g][0], f'Raised: {m}', missile_t, pick=tag, label_code=m))
                 + mine(card(r12[g][1], f'Upright: {r}', rifle_t, pick=tag, label_code=r)))
        pair12 += f'<h3>{name}: {desc}</h3><div class="duo">{cards}</div>'
    close12 = ('<div class="headcols three"><span></span>'
               + ''.join(f'<span>{n}</span>' for _g, n, _p, _d in GENS12) + '</div>')
    for i, row in enumerate(('Raised, firing', 'Upright, with the gun')):
        close12 += (f'<div class="headrow three"><p class="rowlabel">{row}</p>'
                    + ''.join(step_fig(r12[g][i], pair[i], name + (' · my pick' if g == MY12 else ''), LAUNCHER12, w=420)
                              for g, name, pair, _d in GENS12)
                    + '</div>')
    lin12 = lineup([(pair[i], unshift(r12[g][i]), f'{g.title()}, {"raised" if i == 0 else "upright"}')
                    for g, _n, pair, _d in GENS12 for i in (0, 1)], 'The three pairs')
    lin12b = lineup([(legion[1][0], legion[1][1], 'Legionnaire, rifle')]
                    + [(pair[1], unshift(r12[g][1]), f'Slinger, {g}') for g, _n, pair, _d in GENS12],
                    'Upright, beside the Legionnaire (Rifle)')
    in_pair = {c for _g, _n, pair, _d in GENS12 for c in pair}
    all12 = (f'<div class="headrow six"><p class="rowlabel">Block-outs</p>'
             + ''.join(step_fig(L(f), c, lab, BOX11) for c, f, lab in BLOCKS12) + '</div>')
    for row, items in ALL12:
        all12 += (f'<div class="headrow six"><p class="rowlabel">{row}</p>'
                  + ''.join(step_fig(L(F12(c)), c, lab + (' · in the pair' if c in in_pair else ''), BOX11)
                            for c, lab in items)
                  + '</div>')
    notes12 = ''.join(f'<li>{n}</li>' for n in NOTES12)
    # Round 14: the pair with one grip and one barrel width.
    def up_raised(im):  # the raised launcher turned so its barrels point up, as the upright one's
        t = im.crop((440, 40, 760, 320)).rotate(68.2, resample=Image.BICUBIC, expand=True, fillcolor=(0, 0, 0))
        w, h = t.size
        return t.crop((115, 70, 285, 340))  # the barrels, the band and the hand on the grip, inside the turned frame
    def up_upright(im):
        return im.crop((510, 20, 680, 290))
    pair14 = [(c, L(F14(c)), lab) for c, lab in PAIR14]
    pair14_cards = ''.join(mine(card(im, lab, missile_t if i == 0 else rifle_t, pick=True, label_code=c))
                           for i, (c, im, lab) in enumerate(pair14))
    lin14 = lineup([(c, im, 'Raised' if i == 0 else 'Upright') for i, (c, im, _l) in enumerate(pair14)], 'The Slinger')
    lin14b = lineup([(legion[0][0], legion[0][1], 'Legionnaire, sabre'), (legion[1][0], legion[1][1], 'Legionnaire, rifle'),
                     (pair14[0][0], pair14[0][1], 'Slinger, raised'),
                     (pair14[1][0], pair14[1][1], 'Slinger, upright')], 'Beside the Legionnaire')
    UPBOX = (0, 0, 170, 270)
    sm19, lg43 = L('col13f/L10-P-SM19.jpg'), L('col13f/L5-N-LG43.jpg')
    turned14 = (step_fig(up_raised(sm19), 'L10-P-SM19', 'Before, raised (turned upright)', UPBOX, w=255)
                + step_fig(up_upright(lg43), 'L5-N-LG43', 'Before, upright', UPBOX, w=255)
                + step_fig(up_raised(pair14[0][1]), pair14[0][0], 'Now, raised (turned upright)', UPBOX, w=255)
                + step_fig(up_upright(pair14[1][1]), pair14[1][0], 'Now, upright', UPBOX, w=255))
    close14 = ''.join(step_fig(im, c, lab.split(':')[0], LAUNCHER12, w=360) for c, im, lab in pair14)
    raised14 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR14[0][0] else ''), BOX11)
                       for c, f, lab in RAISED14)
    upright14 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR14[1][0] else ''), BOX11)
                        for c, f, lab in UPRIGHT14)
    notes14 = ''.join(f'<li>{n}</li>' for n in NOTES14)
    # Round 15: the Legionnaire's eyes and legs, one handle.
    pair15 = [(c, L(F15(c)), lab) for c, lab in PAIR15]
    pair15_cards = ''.join(mine(card(im, lab, missile_t if i == 0 else rifle_t, pick=True, label_code=c))
                           for i, (c, im, lab) in enumerate(pair15))
    lin15 = lineup([(legion[0][0], legion[0][1], 'Legionnaire, sabre'), (legion[1][0], legion[1][1], 'Legionnaire, rifle'),
                    (pair15[0][0], pair15[0][1], 'Slinger, raised'),
                    (pair15[1][0], pair15[1][1], 'Slinger, upright')], 'Beside the Legionnaire')
    HEAD_L, HEAD_S = (453, 94, 603, 244), (459, 169, 609, 319)
    LEGS_L, LEGS_S = (400, 330, 640, 666), (400, 426, 640, 762)
    four = [(legion[0][0], legion[0][1], 'Legionnaire, sabre', HEAD_L, LEGS_L),
            (legion[1][0], legion[1][1], 'Legionnaire, rifle', (453, 80, 603, 230), LEGS_L),
            (pair15[0][0], pair15[0][1], 'Slinger, raised', HEAD_S, LEGS_S),
            (pair15[1][0], pair15[1][1], 'Slinger, upright', HEAD_S, LEGS_S)]
    eyes15 = ''.join(step_fig(im, c, lab, hb, w=255) for c, im, lab, hb, _lb in four)
    legs15 = ''.join(step_fig(im, c, lab, lb, w=255) for c, im, lab, _hb, lb in four)
    grips15 = (step_fig(up_raised(pair15[0][1]), pair15[0][0], 'Raised (turned upright)', UPBOX, w=255)
               + step_fig(up_upright(pair15[1][1]), pair15[1][0], 'Upright', UPBOX, w=255))
    raised15 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR15[0][0] else ''), BOX11)
                       for c, f, lab in RAISED15)
    upright15 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR15[1][0] else ''), BOX11)
                        for c, f, lab in UPRIGHT15)
    notes15 = ''.join(f'<li>{n}</li>' for n in NOTES15)
    # Round 13: the pair, made to match.
    pair13 = [(c, L(F13(c)), lab) for c, lab in PAIR13]
    pair13_cards = ''.join(mine(card(im, lab, missile_t if i == 0 else rifle_t, pick=True, label_code=c))
                           for i, (c, im, lab) in enumerate(pair13))
    # Not moved back up to the usual frame (unshift): the stowed launcher stands too high for it. The Slinger's tiles
    # sit 6 px lower than the Legionnaire's.
    lin13 = lineup([(c, im, 'Raised' if i == 0 else 'Upright') for i, (c, im, _l) in enumerate(pair13)],
                   'The Slinger')
    lin13b = lineup([(legion[0][0], legion[0][1], 'Legionnaire, sabre'), (legion[1][0], legion[1][1], 'Legionnaire, rifle'),
                     (pair13[0][0], pair13[0][1], 'Slinger, raised'),
                     (pair13[1][0], pair13[1][1], 'Slinger, upright')], 'Beside the Legionnaire')
    close13 = (''.join(step_fig(im, c, lab.split(':')[0], LAUNCHER12, w=360) for c, im, lab in pair13)
               + ''.join(step_fig(L(f), c, lab, LAUNCHER12, w=360) for c, f, lab in BLOCKS13))
    tries13 = ''.join(step_fig(L(F13(c)), c, lab, BOX11) for c, lab in TRIES13)
    ours13 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR13[1][0] else ''), BOX11)
                     for c, f, lab in OURS13)
    raised13 = ''.join(step_fig(L(f), c, lab + (' · in the pair' if c == PAIR13[0][0] else ''), BOX11)
                       for c, f, lab in RAISED13)
    notes13 = ''.join(f'<li>{n}</li>' for n in NOTES13)
    ref = shot(uri(legion[1][1].crop((240, 40, 800, 680)).resize((345, 394)), 'JPEG'), 'The Legionnaire (Rifle), L5-N-LG7: the whole figure',
               345, 'L5-N-LG7')
    html = f'''<title>Colonists Slinger Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
{css()}
<style>
.headrow.wide {{ grid-template-columns: 7rem repeat(5, minmax(0, 1fr)) }}
.headrow.six {{ grid-template-columns: 7rem repeat(6, minmax(0, 1fr)) }}
.headcols.three span {{ align-self: end }}
section h3 {{ margin-top: 8px }}
@media (max-width: 860px) {{ .headrow.wide, .headrow.six {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · the Slinger, round 15</p>
    <h1>Colonists Slinger Concepts</h1>
    <div class="introrow">
      <div class="introtext">
        <p>On the Legionnaire and the Slinger side by side: "Can we give the slinger legionnaire's eye glow and normalize their leg platings", and "Also the missile launcher handle for the slinger". Now the Slinger has the Legionnaire's eyes and leg plates, and its launcher one handle in both forms: <b>{PAIR15[0][0]}</b>, raised to fire, and <b>{PAIR15[1][0]}</b>, stowed while he holds the gun.</p>
        <p class="muted">Every image has a code in its corner. L10-P-SM30 is an edit of round 14's raised painting, L10-P-SM24; L5-N-LG52 of round 14's upright one, L5-N-LG44. NB2 marks an edit by Nano Banana 2.</p>
        <p class="ask"><b>To answer:</b> {ASK15}</p>
      </div>
      <figure class="ref">
        {ref}
        <figcaption>The look it follows: your Legionnaire (Rifle), L5-N-LG7</figcaption>
      </figure>
    </div>
  </div>
  <section aria-labelledby="pair15">
    <h2 id="pair15">The pair</h2>
    <div class="duo">{pair15_cards}</div>
    <div class="lineups">{lin15}</div>
  </section>
  <section aria-labelledby="close15">
    <h2 id="close15">Up close, beside the Legionnaire</h2>
    <h3>The eyes</h3>
    <div class="headrow edits">{eyes15}</div>
    <h3>The legs</h3>
    <div class="headrow edits">{legs15}</div>
    <h3>The handle, both launchers standing upright</h3>
    <div class="headrow edits">{grips15}</div>
  </section>
  <section aria-labelledby="notes15">
    <h2 id="notes15">What changed</h2>
    <ul>{notes15}</ul>
  </section>
  <section aria-labelledby="steps15">
    <h2 id="steps15">How the pair was made</h2>
    <h3>Raised</h3>
    <div class="headrow edits">{raised15}</div>
    <h3>Upright</h3>
    <div class="headrow edits">{upright15}</div>
  </section>
  <details class="round">
    <summary>Round 14: one grip colour and distance, slim barrels</summary>
    <div>
  <div class="intro r14">
        <div class="introrow">
      <div class="introtext">
        <p>On round 13's pair: "The handles are a different color and somewhat differently distances from the player color band. Otherwise its very good." You liked the upright one's dark grip and its slimmer barrels. Now both have the dark grip and the slim barrels, with the grip the same distance behind the band: <b>{PAIR14[0][0]}</b>, raised to fire, and <b>{PAIR14[1][0]}</b>, stowed while he holds the gun.</p>
        <p class="muted">Every image has a code in its corner. L10-P-SM24 is an edit of round 13's raised painting, L10-P-SM19, by way of SM21. L5-N-LG44 is round 13's upright painting, L5-N-LG43, with its grip moved by hand. NB2 marks an edit by Nano Banana 2.</p>
        <p class="desc">Seen side by side with the Legionnaire, you asked for its eye glow and leg plating, and one handle in both forms.</p>
      </div>
    </div>
  </div>
  <section aria-labelledby="pair14">
    <h2 id="pair14">The pair</h2>
    <div class="duo">{pair14_cards}</div>
    <div class="lineups">{lin14}{lin14b}</div>
  </section>
  <section aria-labelledby="close14">
    <h2 id="close14">Up close: the grip, the band and the barrels</h2>
    <div class="headrow edits">{turned14}</div>
    <p class="muted">Both launchers standing upright, the raised one turned to match, at the same scale: before (round 13) and now.</p>
    <div class="headrow edits">{close14}</div>
  </section>
  <section aria-labelledby="notes14">
    <h2 id="notes14">What changed, and what I saw</h2>
    <ul>{notes14}</ul>
  </section>
  <section aria-labelledby="steps14">
    <h2 id="steps14">How the pair was made</h2>
    <h3>Raised</h3>
    <div class="headrow edits">{raised14}</div>
    <h3>Upright</h3>
    <div class="headrow edits">{upright14}</div>
  </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 13: the cage, one launcher in both forms</summary>
    <div>
  <div class="intro r13">
        <div class="introrow">
      <div class="introtext">
        <p>You chose the cage ("the orb looks like it would be rather uncomfortable"), the blue band just behind the mouths, as on the upright one, and the launcher at bt_1's size, its cage behind his back. "It's ok if we only see the barrel sticking out with a grip", and "the grip should stay a constant distance from the end of the barrel". The pair: <b>{PAIR13[0][0]}</b>, raised to fire, and <b>{PAIR13[1][0]}</b>, stowed while it holds the gun.</p>
        <p class="muted">Every image has a code in its corner. L10-P-SM19 is the 19th edit of round 10's Pro painting of the missile form (bt_1 on the earlier check sheets). L5-N-LG43 is an edit of your Legionnaire (Rifle), L5-N-LG7, by way of LG18 and LG23. L13-B-SR is our round 13 block-out. NB2 marks an edit by Nano Banana 2.</p>
        <p class="desc">You found it "very good", apart from the grips: different in colour and in distance from the band.</p>
      </div>
    </div>
  </div>
  <section aria-labelledby="pair13">
    <h2 id="pair13">The pair</h2>
    <div class="duo">{pair13_cards}</div>
    <div class="lineups">{lin13}{lin13b}</div>
  </section>
  <section aria-labelledby="close13">
    <h2 id="close13">Up close: one launcher, two positions</h2>
    <div class="headrow edits">{close13}</div>
    <p class="muted">The paintings, then our block-out of the same launcher: the grip and the band at the same distance behind the mouths in both.</p>
  </section>
  <section aria-labelledby="notes13">
    <h2 id="notes13">What I saw</h2>
    <ul>{notes13}</ul>
  </section>
  <section aria-labelledby="steps13">
    <h2 id="steps13">How the pair was made</h2>
    <h3>Raised</h3>
    <div class="headrow edits">{raised13}</div>
    <h3>Upright: the image models' tries, all on the gun shoulder</h3>
    <div class="headrow edits">{tries13}</div>
    <h3>Upright: our launcher, set in and repainted</h3>
    <div class="headrow edits">{ours13}</div>
  </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 12: three generators</summary>
    <div>
  <div class="intro r12">
        <div class="introrow">
      <div class="introtext">
        <p>You wanted the launcher more interesting than a cylinder: "the launch portion and the anti-matter generation portion". Now it has both. The launch section is three slim barrels bundled side by side, one per missile, with the blue band and the handle. Below them, at the hinge, a generator glows violet. There are three shapes for it, <b>the orb</b>, <b>the ring</b> and <b>the cage</b>, each shown as a pair: raised to fire and stowed upright with the gun.</p>
        <p class="muted">Every image has a code in its corner. L10-P-SM is Colonists round 10, Pro, the Slinger's missile form (SR the rifle form); N is Nano Banana 2, B our block-out; a number after it is an edit of that painting. L10-P-SM13 is the 13th edit of L10-P-SM. L5-N-LG23 is an edit of your Legionnaire (Rifle), L5-N-LG7, by way of round 11's LG18. L12-B-SMo is our round 12 block-out of the missile form with the orb (r the ring, c the cage). Labels say NB2 where Nano Banana 2 made the edit; the rest are Pro's.</p>
        <p class="desc">You chose the cage: "I like the cage. The orb looks like it would be rather uncomfortable".</p>
      </div>
    </div>
  </div>
  <section aria-labelledby="close12">
    <h2 id="close12">Three generators, up close</h2>
    <div class="heads">{close12}</div>
  </section>
  <section aria-labelledby="size12">
    <h2 id="size12">At game size</h2>
    <div class="lineups">{lin12}{lin12b}</div>
  </section>
  <section aria-labelledby="pairs12">
    <h2 id="pairs12">The pairs</h2>
    {pair12}
  </section>
  <section aria-labelledby="notes12">
    <h2 id="notes12">What I saw</h2>
    <ul>{notes12}</ul>
  </section>
  <section aria-labelledby="all12">
    <h2 id="all12">Every painting</h2>
    <div class="heads">{all12}</div>
  </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 11: the slim tube</summary>
    <div>
      <section aria-labelledby="pair11">
        <h2 id="pair11">The pair</h2>
        <p class="desc">You liked the idea and asked for more geometric interest: "a bit more interesting geometrically than just a cylinder".</p>
        <div class="duo">{pair11_cards}</div>
        <div class="lineups">{pair11_lineups}</div>
      </section>
      <section aria-labelledby="close11">
        <h2 id="close11">Up close: the launcher, round 10 and round 11</h2>
        <div class="headrow edits">{close11}</div>
        <p class="muted">The head, the shoulders and the launcher in each form: round 10's boxy pod, then the slim tube, raised to fire and stowed upright.</p>
      </section>
      <section aria-labelledby="all11">
        <h2 id="all11">Every painting</h2>
        <div class="heads">{others11}</div>
      </section>
      <section aria-labelledby="notes11">
        <h2 id="notes11">What I saw</h2>
        <ul>{notes11}</ul>
      </section>
    </div>
  </details>
  <details class="round">
    <summary>Round 10: the first pair, with the boxy pod</summary>
    <div>
      <section aria-labelledby="pair10">
        <h2 id="pair10">The pair</h2>
        <p class="desc">{'You asked for less boxy: "Right now it looks like a giant boombox."'}</p>
        <div class="duo">{pair_cards}</div>
        <div class="lineups">{pair_lineups}</div>
      </section>
      <section aria-labelledby="close10">
        <h2 id="close10">Up close: the launcher, beside the Legionnaire</h2>
        <div class="headrow edits">{close}</div>
        <p class="muted">The head, the shoulders and the launcher: each form of the Slinger beside the Legionnaire's form that carries the gun the same way.</p>
      </section>
      <section aria-labelledby="all10">
        <h2 id="all10">Every painting</h2>
        <div class="heads">{others}</div>
      </section>
      <section aria-labelledby="notes10">
        <h2 id="notes10">What I saw</h2>
        <ul>{notes}</ul>
      </section>
    </div>
  </details>
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (round 15: <code>normalize_col15.py</code>, edits <code>prompts_col15e/</code>; round 14: <code>grip_col14.py</code>, edits <code>prompts_col14e/</code>; round 13: <code>figures_col13.py</code>, <code>composite_col13.py</code>, edits <code>prompts_col12n/</code> and <code>prompts_col13e/</code>; round 12: <code>figures_col12.py</code>, edits <code>prompts_col12e/</code> by Pro and <code>prompts_col12n/</code> by Nano Banana 2; round 11: <code>figures_col11.py</code>, edits <code>prompts_col11e/</code>; round 10: <code>figures_col10.py</code>, <code>prompts_col10/</code>, edits <code>prompts_col10e/</code>). Sizes are placeholders until the design settles them. The Legionnaire: <a href="https://claude.ai/artifact/1SnsXxrS6dLruT3JMW4CSw">Colonists Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'colonists_slinger.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])

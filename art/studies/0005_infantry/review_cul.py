"""Study 0005 Cults review page: the Recruit (the base every other Cults infantry unit is trained from). On top, the
user's changes to round 2 as Pro edits of its four paintings (cul2e/: run_edits.sh, prompts_cul2e/); below, round 2:
two variants of what it wears on head and shoulders, each painted by both image models; at game size beside the other
factions' picks. Every image carries its code (review_r2.code): C2-P-RH = Cults round 2 (round 1 had the Militant),
Pro, Recruit with the hood; an edit adds a number (C2-P-RH1). Round 2's page alone is this script at commit 22e058e18.

python3 review_cul.py OUT_DIR   (OUT_DIR holds cul2/, cul2e/ and inputs_cul2/ from render.py --round cul2,
make_inputs.py, run.sh and run_edits.sh; writes OUT_DIR/cults_infantry.html)
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

from review import MODELS, tile, uri
from review_r2 import PX, TRUE, card, code, painting, shot

ROUND = 'cul2'
INPUTS = 'inputs_cul2'
PREVIEWS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'artifacts', 'art_director',
                        'previews')

UNITS = [
    ('recruit', 'Recruit, head wrap', 'RE · player colour on the head wrap and scarf',
     'A blue cloth head wrap with its loose end down the back, the face bare, and a blue scarf round the neck with '
     'one end down the chest.'),
    ('recruit_hood', 'Recruit, hood and shawl', 'RH · player colour on the hood and shawl',
     'A hooded shawl of blue cloth: the hood shades the face, the shawl falls over the shoulders and upper arms to '
     'mid-chest.'),
]
BODY = ('Both: a thin, tired, slightly stooped figure; a ragged, hip-length linen tunic belted with rope over a loose '
        'shirt with rolled sleeves; baggy dark-brown trousers, ripped at the left knee and patched on the right shin, '
        'bunched above cloth wraps at the ankles; sandals. A short shovel over the right shoulder, a cloth sack for '
        'crystals at the left hip, a crystal shard on a cord.')
# The other factions' picks at game size, beside the Recruits: (code, preview folder).
OTHERS = [('G4-P-PK1', 'peacekeeper', 'Peacekeeper'), ('S5-N-AG2', 'agent', 'Agent'), ('S5-N-GU4', 'guard', 'Guard')]
# The user on round 2 (2026-12-16): "Let's make the patch on the pants team-colored as well. Also shovel isn't probably
# what we want as their tool since they will also use it to fight. Maybe they're just collecting with their hands,
# hence why they carry crystals in such small amounts". Pro edits of the four paintings: (code, file, label, model).
EDITS = [
    ('C2-P-RE1', 'cul2e/C2-P-RE1.jpg', 'Head wrap · Pro', 'gemini-3-pro-image'),
    ('C2-N-RE1', 'cul2e/C2-N-RE1.jpg', 'Head wrap · Nano Banana 2', 'gemini-3.1-flash-image'),
    ('C2-P-RH1', 'cul2e/C2-P-RH1.jpg', 'Hood · Pro', 'gemini-3-pro-image'),
    ('C2-N-RH1', 'cul2e/C2-N-RH1.jpg', 'Hood · Nano Banana 2', 'gemini-3.1-flash-image'),
]
EDIT_NOTES = [
    'The shovel is gone, and with it the sack and its strap: if Recruits gather by hand, the few crystals they carry '
    'ride in their hands. When the model is made, a Recruit carrying a load would hold the glowing crystals against '
    'its chest, which is the load the design wants visible.',
    'The hands are wrapped in strips of cloth, for handling crystals and for fighting. Its melee attack is then its '
    'fists: the weakest in the game (3 damage), which fits a frail Recruit, and the augmented looks can make those '
    'fists ferocious.',
    'The patch on the trousers is player blue in all four, and shows as a blue point on the legs even at 64 px.',
    'Nano Banana 2\'s Recruits let the right arm hang at the side, as asked; in Pro\'s, the right hand stayed in front '
    'of the belly as a fist. The model\'s standing pose is ours to set either way.',
    'Everything else is as in round 2 below: Pro edits change only what they are asked to.',
]
# The user's pick (2026-12-16): "I like c2-n-re1. Save the hoods for disciples maybe I like them", then "Let's make
# the sash team colored also" (the rope belt became a blue sash: C2-N-RE2), then "go for the c2-P-re1 style scarf for
# the base recruit": C2-N-RE5, C2-N-RE2 with C2-P-RE1's wound head wrap and thick scarf (a Pro edit from words alone,
# prompts_cul2e/wrap_*; RE3 and RE4, edits given C2-P-RE1 as the reference, took its older face too, and RE3 the sash).
PICK = ('C2-N-RE5', 'cul2e/C2-N-RE5.jpg')
PICK_NOTES = [
    'C2-N-RE2 (your pick with the sash) with C2-P-RE1\'s head cloth, as you asked: the blue cloth wound round the head '
    'and a thick scarf round the neck. RE3 and RE4 were tries given C2-P-RE1 as the reference: both took its older '
    'face, and RE3 lost the sash. RE5 was made from a description alone and keeps your pick\'s face.',
    'Player colour: the head wrap and scarf, the sash, and the patch on the trousers. At 64 px the blue runs from the '
    'head down the front.',
    'No tool: Recruits gather crystals with their hands and fight with them, the hands wrapped in cloth. A Recruit '
    'carrying a load would hold the glowing crystals in its hands, the load the design wants visible.',
    'Saved as the Recruit\'s concept reference, in place of C2-N-RE2. The hood and shawl (C2-P-RH1, C2-N-RH1) are '
    'kept for the Disciple.',
]
# How the Recruit changes with augmentation (user, 2026-12-16: "Let's go over how the recruit changes with
# augmentations first"; "Metabolic augmentation should change the recruit into a slightly lower more
# animalistic/athletic stance", with C2-N-RE2's "slightly more unfurled scarf"; "C3-P-RM is good"; then "C3-P-RC looks
# good C3-P-RB looks a little too different in terms of stance from the metabolism only"). Round 3: figures_cul3.py,
# prompts_cul3/, look references C2-N-RE4 (Constitution) and C2-N-RE2 (Metabolism, both). Both was then remade as Pro
# edits of C3-P-RM (prompts_cul3e/both_*): RB1 and RB2 from words alone, RB3 with a crop of C3-P-RC's body, its head
# masked out, as the reference.
# The four looks: (short name, code, file, caption, picked by the user)
AUG = [
    ('unaugmented', 'C2-N-RE5', 'cul2e/C2-N-RE5.jpg', 'Unaugmented: frail · the base', True),
    ('Constitution', 'C3-P-RC', 'cul3/gemini-3-pro-image_recruit_con_0.jpg', 'Constitution: tougher, slower', True),
    ('Metabolism', 'C3-P-RM', 'cul3/gemini-3-pro-image_recruit_met_0.jpg', 'Metabolism: faster, frailer', True),
    ('both', 'C3-P-RB2', 'cul3e/C3-P-RB2.jpg', 'Both: tougher and faster', True),
]
AUG_NOTES = [
    'The design: at the Altar the cult\'s members "consume Space Crystals and fuse them into their flesh". So the crystal '
    'shows in the body: as hard plates grown out through the skin where it makes them tougher, and as glowing veins and '
    'eyes where it makes them faster. One look per combination, whatever the research level.',
    'Constitution, your pick C3-P-RC: heavy and powerful, upright on wide-set feet, the sleeves torn off, crystal plates '
    'on the shoulders, forearms and back.',
    'Metabolism, your pick C3-P-RM: thinner still, in a low, animal-like crouch, hands forward like claws, glowing veins '
    'and eyes, the wrap\'s loose end streaming as in C2-N-RE2.',
    'Both, your pick C3-P-RB2: Metabolism\'s crouch with Constitution\'s build and crystal, bare from the waist up, '
    'remade on C3-P-RM (below).',
    'At 64 px the four read apart: the base slim and upright, Constitution broad and upright with cyan shoulders, '
    'Metabolism low, Both low with cyan shoulders and arms. Trained units keep their augmentations, so the Militant and '
    'the Gunner will be these four bodies, armed.',
    'The cyan is still the game\'s placeholder for the crystals, whose own colour isn\'t chosen yet; these looks lean on it.',
]
# Both, remade on the Metabolism pick: (code, file, caption, picked by the user)
BOTH = [
    ('C3-P-RB1', 'cul3e/C3-P-RB1.jpg', 'From words alone', False),
    ('C3-P-RB2', 'cul3e/C3-P-RB2.jpg', 'From words, told to be bulkier', True),
    ('C3-P-RB3', 'cul3e/C3-P-RB3.jpg', 'With C3-P-RC\'s body as reference', False),
]
BOTH_NOTES = [
    'You found C3-P-RB\'s stance too different from Metabolism\'s, so Both now starts from your Metabolism pick: Pro '
    'edited C3-P-RM, keeping its crouch, its hands, its face with the glowing eyes and veins, and the streaming wrap, '
    'and gave it Constitution\'s build and crystal plates.',
    'C3-P-RB1 and C3-P-RB2 were made from a description alone. In both, Pro took the tunic away and bared the chest, '
    'which none of the other looks does.',
    'C3-P-RB3 had a crop of C3-P-RC\'s body as its reference, with the head masked out so that the face stays '
    'C3-P-RM\'s. It keeps the tunic over the chest, tears the sleeves off and has C3-P-RC\'s shards on both shoulders, '
    'so it matches your Constitution pick. It was my pick; you picked C3-P-RB2, the strongest change of the four.',
    'At 64 px all three read as Metabolism\'s crouch with cyan on the shoulders and arms: they differ from Metabolism '
    'more in the crystal than in the outline.',
]
# Round 3's other paintings, kept for reference: (code, file, caption)
AUG_OTHERS = [
    ('C3-N-RC', 'cul3/gemini-3.1-flash-image_recruit_con_0.jpg', 'Constitution, Nano Banana 2'),
    ('C3-N-RM', 'cul3/gemini-3.1-flash-image_recruit_met_0.jpg', 'Metabolism, Nano Banana 2'),
    ('C3-P-RB', 'cul3/gemini-3-pro-image_recruit_both_0.jpg', 'Both, Pro: fists up'),
    ('C3-N-RB', 'cul3/gemini-3.1-flash-image_recruit_both_0.jpg', 'Both, Nano Banana 2: fists up'),
]
# Round 4 (2026-12-16): the Militant and the Gunner, the base Recruit armed (user: "The training into militant/gunner
# should primarily be a question of arming"); figures_cul4.py, prompts_cul4/, look reference C2-N-RE5. The Militant
# with its rifle across the chest (militant_port) is my variant after self-review.
ARMED_ROUND = 'cul4'
ARMED = [  # (unit key, title, what it shows, the model of my pick, the model of the user's pick)
    ('militant', 'Militant, rifle low at the hip', 'the cheap light automatic, held as I first built it', None,
     'gemini-3.1-flash-image'),
    ('militant_port', 'Militant, rifle across the chest', 'the same rifle, held where it shows', 'gemini-3-pro-image',
     None),
    ('gunner_shoulder', 'Gunner, rifle over the shoulder', 'your direction: the default carry',
     'gemini-3.1-flash-image', 'gemini-3.1-flash-image'),
    ('gunner', 'Gunner, rifle low at the hip', 'my first try', None, None),
]
ARMED_NOTES = [
    'Both are the base Recruit, C2-N-RE5, with a weapon and its ammunition, as you said ("primarily a question of '
    'arming"). Both models kept the person and the clothes and only added the weapon.',
    'The Militant has "the cheapest available equipment that still works" (the design): a short, crude automatic '
    'rifle of rusty scrap and old wood, a curved magazine, wire and cloth bindings, a rope sling, and a spare magazine '
    'in the sash.',
    'Held low at the hip, as I first built it, the brown rifle is lost against the dark trousers at 64 px, and the '
    'Militant hardly differs from a Recruit. Across the chest it shows against the light tunic, and its barrel rises '
    'above the left shoulder, which reads even at true size. That was my pick; you picked C4-N-MI, held low.',
    'The Gunner carries the design\'s "long, heavy rifle out of proportion to its body, the one well-made object" on '
    'the figure: dark oiled steel and wood, a thick barrel with a big muzzle brake, a box magazine, a scope, and big '
    'brass cartridges on a strap across the chest. It is oversized by its bulk more than by its length: held forward, '
    'it reaches 20.4 su from the centre, inside the 21.5 su the design allows thin parts.',
    'Over the shoulder, as you asked: the barrel rises behind the head, the most distinctive outline of the Cults '
    'infantry at true size. The muzzle stands at 37 su, above the head (the design caps the width, not the height), '
    'and the rifle reaches only 12 su out. Carried this way, the bipod is folded.',
    'C4-N-GS holds the grip with its right hand; in C4-P-GS that hand hangs empty and the rifle seems to lean against '
    'the body. At game size the two are the same. Your pick: C4-N-GS.',
    'Then the same weapons on the three augmented bodies: above.',
]
# Round 5 (2026-12-16): the Militant and the Gunner on the three augmented bodies (figures_cul5.py, prompts_cul5/, each
# look painted with its augmented Recruit as the look reference); then the Both Gunner remade as a Pro edit of C5-N-GM
# (prompts_cul5e/gb_*), because both paintings of it changed the carry. The user then saw that the Militants did not
# hold their rifles ("We can adjust the postures and hand positions of augmented recruits to give them weapons"): Pro
# edits moved the hands onto the rifle (prompts_cul5e/mil_*), and the Both Militant was rebuilt from C5-N-MM1 with
# C3-P-RB2's body (prompts_cul5e/mb_*), as the Both Gunner was.
LOOKS4 = [  # (unit, [(code, file, caption, picked by the user)])
    ('Militant', [('C4-N-MI7', 'cul4e/C4-N-MI7.jpg', 'Unaugmented', True),
                  ('C5-N-MC7', 'cul5e/C5-N-MC7.jpg', 'Constitution', True),
                  ('C5-N-MM17', 'cul5e/C5-N-MM17.jpg', 'Metabolism', True),
                  ('C5-N-MB19', 'cul5e/C5-N-MB19.jpg', 'Both', True)]),
    ('Gunner', [('C4-N-GS', 'cul4/gemini-3.1-flash-image_gunner_shoulder_0.jpg', 'Unaugmented', True),
                ('C5-N-GC', 'cul5/gemini-3.1-flash-image_gunner_con_0.jpg', 'Constitution', True),
                ('C5-N-GM', 'cul5/gemini-3.1-flash-image_gunner_met_0.jpg', 'Metabolism', True),
                ('C5-N-GB2', 'cul5e/C5-N-GB2.jpg', 'Both', True)]),
]
HANDS = [  # the Militant's hands before and after: (look, before code, before file, after code, after file)
    ('Unaugmented', 'C4-N-MI', 'cul4/gemini-3.1-flash-image_militant_0.jpg', 'C4-N-MI3', 'cul4e/C4-N-MI3.jpg'),
    ('Constitution', 'C5-N-MC', 'cul5/gemini-3.1-flash-image_militant_con_0.jpg', 'C5-N-MC3', 'cul5e/C5-N-MC3.jpg'),
    ('Metabolism', 'C5-N-MM', 'cul5/gemini-3.1-flash-image_militant_met_0.jpg', 'C5-N-MM1', 'cul5e/C5-N-MM1.jpg'),
    ('Both', 'C5-N-MB', 'cul5/gemini-3.1-flash-image_militant_both_0.jpg', 'C5-N-MB5', 'cul5e/C5-N-MB5.jpg'),
]
HAND_BOX = (400, 270, 720, 590)
# Then the rifle recoloured to stand out from the dirt (prompts_cul5e/rc_*, edits 6, 7, 8 on each look); the user picked
# 7, red wood. The Metabolism looks held it at the magazine: the right hand moved to the grip (prompts_cul5e/grip*_*,
# with C4-N-MI7's grip as a reference), the Both look rebuilt from MM13 (mb_2), a pale blue ejection port darkened (port_*).
GRIP = [  # (look, before code, before file, after code, after file)
    ('Metabolism', 'C5-N-MM7', 'cul5e/C5-N-MM7.jpg', 'C5-N-MM17', 'cul5e/C5-N-MM17.jpg'),
    ('Both', 'C5-N-MB7', 'cul5e/C5-N-MB7.jpg', 'C5-N-MB19', 'cul5e/C5-N-MB19.jpg'),
]
GRIP_BOX = (440, 360, 680, 600)
RIFLE_LOOKS = [('Unaugmented', 'cul4e/C4-N-MI', 'C4-N-MI'), ('Constitution', 'cul5e/C5-N-MC', 'C5-N-MC'),
               ('Metabolism', 'cul5e/C5-N-MM', 'C5-N-MM'), ('Both', 'cul5e/C5-N-MB', 'C5-N-MB')]
RIFLE = [  # (name, the edit number on each look, picked by the user)
    ('Brown, as it was', ('3', '3', '1', '5'), False),
    ('6 · dark metal, the wood kept', ('6', '6', '6', '6'), False),
    ('7 · red wood', ('7', '7', '7', '7'), True),
    ('8 · all black', ('8', '8', '8', '8'), False),
]
NOW_NOTES = [
    'The rifle in red wood, as you picked (7): its metal blackened and worn grey at the edges, its wood a reddish '
    'varnish. It now shows against the dirt and the tunic even at true size, as a small red mark at the hip.',
    'The Metabolism and Both Militants held it by the receiver, at the magazine, as you saw. Now their right hands are '
    'behind it, wrapped round the grip where the stock joins the receiver, as in C4-N-MI7 and C5-N-MC7: before and '
    'after below.',
    'How: from C5-N-MM7, Pro edits in words alone kept the hand at the magazine (C5-N-MM9 to MM12, MM14 to MM16); with '
    'C4-N-MI7\'s grip as a reference it moved (MM13). The Both Militant didn\'t move in six tries (MB9 to MB16), so '
    'it is MM13 rebuilt with C3-P-RB2\'s body (MB18), as MB5 and the Both Gunner were. A last edit turned an ejection '
    'port that had gone pale blue back to dark steel (MM17, MB19).',
    'In the game these colours become the model\'s materials. The red wood is the only strong colour on the figure '
    'besides the player colour; if it ever reads as a red or orange player\'s colour, the model can deepen it.',
]
LOOKS4_OTHERS = [  # (code, file, caption)
    ('C5-N-MC4', 'cul5e/C5-N-MC4.jpg', 'Militant, Constitution: C5-N-MC\'s left arm moved, another try'),
    ('C5-N-MB3', 'cul5e/C5-N-MB3.jpg', 'Militant, both: C5-N-MB\'s left arm moved'),
    ('C4-N-MI4', 'cul4e/C4-N-MI4.jpg', 'Militant, unaugmented: both hands on, the rifle raised'),
    ('C5-N-MM2', 'cul5e/C5-N-MM2.jpg', 'Militant, Metabolism: both hands on, the rifle raised'),
    ('C5-N-MB1', 'cul5e/C5-N-MB1.jpg', 'Militant, both: both hands on, the rifle raised'),
    ('C5-P-MC', 'cul5/gemini-3-pro-image_militant_con_0.jpg', 'Militant, Constitution, Pro'),
    ('C5-P-MM', 'cul5/gemini-3-pro-image_militant_met_0.jpg', 'Militant, Metabolism, Pro'),
    ('C5-P-MB', 'cul5/gemini-3-pro-image_militant_both_0.jpg', 'Militant, both, Pro'),
    ('C5-P-GC', 'cul5/gemini-3-pro-image_gunner_con_0.jpg', 'Gunner, Constitution, Pro'),
    ('C5-P-GM', 'cul5/gemini-3-pro-image_gunner_met_0.jpg', 'Gunner, Metabolism, Pro'),
    ('C5-P-GB', 'cul5/gemini-3-pro-image_gunner_both_0.jpg', 'Gunner, both, Pro'),
    ('C5-N-GB', 'cul5/gemini-3.1-flash-image_gunner_both_0.jpg', 'Gunner, both, Nano Banana 2'),
    ('C5-N-GB1', 'cul5e/C5-N-GB1.jpg', 'Gunner, both: C5-N-GM edited, words only'),
]
LOOKS4_NOTES = [
    'Each weapon on the three augmented bodies you picked (C3-P-RC, C3-P-RM, C3-P-RB2), painted with that Recruit as '
    'the look reference, so that a Militant or a Gunner shows its augmentations as a Recruit does.',
    'You were right: the Militants were not holding their rifles. C5-N-MC held it with neither hand; C4-N-MI, '
    'C5-N-MM and C5-N-MB with the right hand only, the left hanging empty beside it. The Gunners do hold theirs, the '
    'right hand round the grip as in C4-N-GS.',
    'Why: the painters took the arms from the augmented Recruits, whose hands hang empty. And from this camera our '
    'block-out\'s left arm, reaching forward to the fore-end, runs straight down the screen, like an arm hanging.',
    'The fix adjusts the posture, as you said: Pro edits that move the hands onto the rifle and change nothing else '
    '(C4-N-MI3, your C4-N-MI; C5-N-MC3; C5-N-MM1), and C5-N-MB5, MM1 rebuilt with C3-P-RB2\'s body, as the Both '
    'Gunner was, so that the two match. All four keep the rifle low at the hip, as you picked; the right hand round '
    'the grip, the left under the fore-end.',
    'Other tries, under the paintings below: C5-N-MC4 and C5-N-MB3 also hold it in both hands; C4-N-MI4, C5-N-MM2 and '
    'C5-N-MB1 raised the rifle across the hips, a clear hold but not yours. Left out: C5-N-MC1, MC2 and MB2 (the left '
    'hand still hanging), C4-N-MI1 (a mark on a wrap), C4-N-MI2 (a glow on the unaugmented arms), C5-N-MC5 and MB4 '
    '(rebuilt from MI1 and MM1, the crystal overgrown).',
    'The Gunners are Nano Banana 2\'s, the painter of your two picks: its Constitution and Metabolism Gunners keep '
    'the steep carry over the shoulder of C4-N-GS.',
    'Pro\'s Gunners, and both painters\' Both Gunner, laid the rifle flat across the shoulders with no hand on it: a '
    'different carry. So the Both Gunner is your C3-P-RB2 recipe again, C5-N-GM edited to give it the Both body: '
    'C5-N-GB1 from words alone, C5-N-GB2 with C3-P-RB2\'s body as reference, whose plates match it best (my pick).',
    'At 64 px the four looks of each unit read apart as the Recruit\'s do: slim and upright, broad with cyan shoulders, '
    'low and crouched, low with cyan arms; the weapon tells Militant from Gunner in every look.',
    'The Constitution Gunner\'s muzzle stands highest, at about 39 su: the sprite frame must allow it.',
]
# Round 7 (2026-12-16): the Disciple's augmented looks (figures_cul7.py, prompts_cul7/: each painted with its augmented
# Recruit as the reference for the body and C6-N-DS2 as the reference for the dress and the staff).
DISCIPLE4_ROUND = 'cul7'
DISCIPLE4 = [  # (unit key, look, my pick: a model or an edit's code, [(edit code, file, caption)])
    ('disciple_con', 'Constitution', 'C7-P-DC11', [
        ('C7-P-DC4', 'cul7e/C7-P-DC4.jpg', 'Edited: the hand on the staff, the eyes; you liked it, but the hood was short'),
        ('C7-P-DC11', 'cul7e/C7-P-DC11.jpg', 'Edited: the long hood and shawl back')]),
    ('disciple_met', 'Metabolism', 'C7-P-DM1', [
        ('C7-P-DM1', 'cul7e/C7-P-DM1.jpg', 'Edited: the right hand round the staff')]),
    ('disciple_both', 'Both', 'gemini-3.1-flash-image', []),
]
# The user (2026-12-16): "They should all have glowing eyes even the disciple without any augmentations": Pro edits
# (prompts_cul7e/eyes_*) of C6-N-DS2 (cul7e_ds: DS4, DS5) and C7-P-DC1 (cul7e_dc: DC4, DC5); then "And DC4 DM is not
# holding the staff" (dm_*: C7-P-DM1 to DM3) and "DC4 is good but actually the [hood] is a bit short suddenly and is
# like halfway to being a scarf again" (hood_*: DC6 to DC8; peak_*: DC9, DC10 from DC8; drape_*: DC11 from DC7).
DISCIPLE4_BASE = [('C6-N-DS4', 'cul6e/C6-N-DS4.jpg', 'DS2 with glowing eyes'),
                  ('C6-N-DS5', 'cul6e/C6-N-DS5.jpg', 'DS2 with brighter eyes')]
DISCIPLE4_BASE_PICK = 'C6-N-DS4'  # chosen by the user, 2026-12-16 ("C6-N-DS4")
STRIP_BOX = (300, 40, 760, 740)  # the figure, its staff and some of its shadow, in every painting
STRIP_FONT = '/usr/share/fonts/liberation-sans-fonts/LiberationSans-Bold.ttf'


def picks_strip(ims, gap=6):
    """The picks side by side in one image at the same scale, each with its code and look in the corner (the user,
    2026-12-16: "Can you show me all the recommended ones in a single strip")."""
    w, h = STRIP_BOX[2] - STRIP_BOX[0], STRIP_BOX[3] - STRIP_BOX[1]
    out = Image.new('RGB', (len(ims) * w + (len(ims) - 1) * gap, h), (28, 30, 30))
    d = ImageDraw.Draw(out)
    font = ImageFont.truetype(STRIP_FONT, 20)
    for i, (c, im, cap, _p) in enumerate(ims):
        x = i * (w + gap)
        out.paste(im.crop(STRIP_BOX), (x, 0))
        text = f"{c} · {cap.split(' ·')[0]}"
        tw = d.textlength(text, font=font)
        d.rectangle((x + 6, 6, x + 22 + tw, 38), fill=(12, 14, 14))
        d.text((x + 14, 10), text, font=font, fill=(255, 255, 255))
    return out


DISCIPLE4_NOTES = [
    'Glowing eyes on all four, as you asked; you chose C6-N-DS4\'s softer glow. The glowing veins stay Metabolism\'s '
    'and Both\'s.',
    'Constitution, C7-P-DC11: C7-P-DC4 with the long hood and shawl back, as you asked, the crystal shards breaking out '
    'through the shawl. From words alone and with a crop of DS4\'s hood, Pro added long flaps down the sides (DC6, '
    'DC7); with a crop of DB\'s, the hood rose to a tall point and the eyes dimmed (DC8, lowered in DC9 and DC10). DC11 '
    'is DC7 with the flaps cut back.',
    'Metabolism, C7-P-DM1: as you saw, its right hand only touched the staff, and it also had a third hand, low in '
    'front, which I had missed. A Pro edit from words closed the right hand round the staff, and the extra hand went '
    'with it (DM2 and DM3 are the same edit worded otherwise).',
    'Both, C7-N-DB: two hands, the right one round the staff. C7-P-DB moved the staff into the left hand, as C7-N-DM '
    'did.',
    'The augmented looks are painted over our block-outs of the augmented Recruit\'s body in the Disciple\'s hood, '
    'shawl, bag and staff, with that Recruit as the reference for the body (C3-P-RC, C3-P-RM, C3-P-RB2) and C6-N-DS2 '
    'for the rest. Constitution stands upright; Metabolism and Both crouch low, the left hand open and ready.',
    'At true size the staff\'s line and its glowing top mark all four; the crystal on the Constitution and Both '
    'shoulders shows as cyan glints, and the eyes as a point of cyan in the hood.',
]
# Round 6 (2026-12-16): the Disciple (figures_cul6.py, prompts_cul6/, C2-N-RH1 as the look reference): the hood and
# shawl the user kept for it, the sash and patch, the bags of sand the user asked for, and three caster's props.
DISCIPLE_ROUND = 'cul6'
DISCIPLE = [  # (unit key, title, what it holds, the model of the user's pick)
    ('disciple_staff', 'Disciple, crystal staff', 'a tall staff, a raw crystal bound to its top', 'gemini-3.1-flash-image'),
    ('disciple_hands', 'Disciple, crystal in its hands', 'a raw crystal cradled before the chest', None),
    ('disciple_lantern', 'Disciple, crystal lantern', 'a staff with a cage hanging from its top', None),
]
# The user (2026-12-16): "I liked the longer hood thing from c2-p-rh1. Let's keep it to just 1 bag and I like the stick
# from c6-n-ds": Pro edits of C6-N-DS (prompts_cul6e/ds_*; DS1 with C2-P-RH1, DS2 with a crop of its hood, DS3 words).
DISCIPLE_EDITS = [  # (code, painting, caption)
    ('C6-N-DS', 'cul6/gemini-3.1-flash-image_disciple_staff_0.jpg', 'Before'),
    ('C6-N-DS1', 'cul6e/C6-N-DS1.jpg', 'C2-P-RH1 as the reference'),
    ('C6-N-DS2', 'cul6e/C6-N-DS2.jpg', 'A crop of its hood as the reference'),
    ('C6-N-DS3', 'cul6e/C6-N-DS3.jpg', 'From words alone'),
]
DISCIPLE_PICK = 'C6-N-DS2'  # the user, 2026-12-16: "C6-N-DS1 is good", then "Actually no DS2"
DISCIPLE_NOTES = [
    'Your changes to C6-N-DS: its stick kept, C2-P-RH1\'s longer hood and shawl, one bag of sand. Three Pro edits: '
    'DS1 with all of C2-P-RH1 as the reference, DS2 with a crop of its hood and shawl, DS3 from words alone.',
    'Your pick, and mine: C6-N-DS2, the closest to C2-P-RH1: the hood rises to a soft peak and the shawl falls over the shoulders '
    'and upper arms to below the chest, its edge ragged. DS1 and DS3 also grew a long cape down the right side, and '
    'DS3\'s hood rises to a tall point. All three kept the stick, the pose and the hand on it; the one bag hangs at the '
    'front, by the knot.',
    'The bag holds the sand it throws for Shroud, so the Shroud cloud would be swirling sand and dust, not mist: to '
    'settle when we make the effect.',
    'At true size the staff\'s line and its glowing top set the Disciple apart from the Recruit, from the Militant with '
    'its rifle at the hip and from the Gunner with its rifle over the shoulder.',
    'The staff\'s top stands at about 39 su, as high as the Gunner\'s muzzle: the sprite frame must allow it.',
    'Next: its four augmented looks, as for the Militant; then how it looks channelling Shroud (its illusions play the '
    'same animation), the sand cloud itself, and how the owner sees its illusions.',
]
DISCIPLE_FIRST_NOTES = [
    'The design: the Cults\' spell caster, trained from a single Recruit, a "higher rank" who rose by consuming '
    'crystals. No weapon. It channels Shroud, a cloud centred on it, standing still, and casts Mirage, four illusions '
    'of itself that its owner sees differently.',
    'On the base Recruit\'s body: the hood and shawl (C2-N-RH1 as the look reference) in place of the head wrap and '
    'scarf, the sash and the trouser patch kept, three cloth bags of sand on the sash (you asked for bags while it '
    'was being painted), and a caster\'s prop in three variants. You chose the staff, with C6-N-DS\'s stick.',
    'At true size the crystal in its hands showed only as a glow on the chest, and the lantern read like a dimmer '
    'staff, with more to model and animate (a hanging cage would swing). All six kept the camera, the size and the '
    'pose on the first try.',
]
MY_PICK = (None, None)  # round 2's "my pick" (C2-P-RH) is history now
NOTES = [
    'All four kept the camera, the size and the shadow on the first try.',
    'Your direction shows in all four: wide dark trousers bunched above cloth wraps, a frayed linen tunic, a ripped '
    'knee and a red patch, sandals.',
    '"Frail" (the design\'s word for the Recruit) came out as old in all four; C2-N-RE looks the youngest. If '
    'Recruits should be younger, thin from hunger rather than age, I\'ll say so in the prompt.',
    'The head wrap: Pro made it a turban (C2-P-RE), Nano Banana 2 a bandana with a tail (C2-N-RE). I\'d keep the '
    'cult\'s look clear of real-world dress, so if you prefer the wrap, I\'d take Nano Banana 2\'s.',
    'At 64 px the hood and shawl give the biggest patch of player colour, and from every side; the head wrap shows '
    'as a blue dot over a thin scarf. The linen tunic is close to the dirt\'s colour at that size, so the dark '
    'trousers and the blue carry the figure; a whiter linen would help.',
    'The crystal token shows as a cyan point even at 64 px. Its colour is the game\'s current placeholder: the '
    'crystals\' own look isn\'t chosen yet.',
    'Pro\'s hooded Recruit (C2-P-RH) has glowing crystals in its sack. The design has a worker show its load when it '
    'carries one, so that could become the carrying look, with a limp, empty sack otherwise.',
    'This is the unaugmented Recruit. Its three augmented looks (Constitution, Metabolism, both) and the Militant, '
    'Gunner and Disciple come after, as changes from this base.',
]


def strip(tiles, label, alt):
    """A row of 64 px tiles with their names and codes, enlarged, and again at true size."""
    px = PX
    im = Image.new('RGB', (px * len(tiles), px))
    for i, (t, _n, _c) in enumerate(tiles):
        im.paste(t, (i * px, 0))
    names = ', '.join(f'{n} ({c})' for _t, n, c in tiles)
    spans = ''.join(f'<span>{n}<code>{c}</code></span>' for _t, n, c in tiles)
    src = uri(im)
    return f'''<figure class="lineup" style="--n: {len(tiles)}">
  <figcaption>{label}</figcaption>
  <img class="px" src="{src}" alt="{alt} at 64 px per tile, enlarged: {names}" width="{px * len(tiles)}" height="{px}">
  <div class="names" aria-hidden="true">{spans}</div>
  <img class="true" src="{src}" alt="{alt} at true size on a 1920 px wide screen: {names}" width="{round(px * len(tiles) * TRUE)}" height="{round(px * TRUE)}">
  <span class="truelabel">true size</span>
</figure>'''


def main(out):
    edits = [(c, Image.open(os.path.join(out, f)).convert('RGB'), label, m) for c, f, label, m in EDITS]
    edit_cards = ''.join(card(im, label + (' · picked, then the sash' if c == 'C2-N-RE1' else ''), 'Recruit', label_code=c)
                         for c, im, label, _m in edits)
    pick_im = Image.open(os.path.join(out, PICK[1])).convert('RGB')
    pick_card = card(pick_im, 'The base: your pick with C2-P-RE1\'s scarf', 'Recruit', label_code=PICK[0])
    def load(f):
        return Image.open(os.path.join(out, f)).convert('RGB')
    four = [(n, c, load(f), cap, p) for n, c, f, cap, p in AUG]
    four_cards = ''.join(card(im, cap, 'Recruit', pick=p, label_code=c) for _n, c, im, cap, p in four)
    four_row = strip([(tile(im, PX), n, c) for n, c, im, _cap, _p in four], 'The four looks at game size',
                     'The Recruit\'s four looks')
    aug_notes = ''.join(f'<li>{n}</li>' for n in AUG_NOTES)
    both = [(c, load(f), cap, p) for c, f, cap, p in BOTH]
    both_cards = ''.join(card(im, cap, 'Recruit, both augmentations', pick=p, label_code=c) for c, im, cap, p in both)
    met = next(im for _n, c, im, _cap, _p in four if c == 'C3-P-RM')
    both_row = strip([(tile(met, PX), 'Metabolism', 'C3-P-RM')] + [(tile(im, PX), 'both', c) for c, im, _cap, _p in both],
                     'Beside the Metabolism pick', 'The Metabolism pick and the three tries at Both')
    both_notes = ''.join(f'<li>{n}</li>' for n in BOTH_NOTES)
    aug_others = ''.join(card(load(f), cap, 'Recruit', label_code=c) for c, f, cap in AUG_OTHERS)
    armed = []
    armed_tiles = [(tile(pick_im, PX), 'Recruit', PICK[0])]
    for key, title, sub, mine, theirs in ARMED:
        cards = [card(Image.open(os.path.join(out, f'inputs_{ARMED_ROUND}', f'{key}.png')).convert('RGB'),
                      'Our block-out', title, label_code=code(ARMED_ROUND, None, key))]
        for m, label in MODELS:
            im = painting(out, ARMED_ROUND, m, key)
            if im:
                cards.append(card(im, label + (' · my pick' if m == mine else ''), title, pick=m == theirs,
                                  label_code=code(ARMED_ROUND, m, key)))
                armed_tiles.append((tile(im, PX), title.split(',')[0], code(ARMED_ROUND, m, key)))
        armed.append(f'''<section class="unit" aria-labelledby="u-{key}">
  <div class="unithead"><h3 id="u-{key}">{title}</h3><span class="size">{sub}</span></div>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    armed_row = strip(armed_tiles, 'At game size, beside the base Recruit',
                      'The base Recruit, the Militants and the Gunners, by both models')
    armed_notes = ''.join(f'<li>{n}</li>' for n in ARMED_NOTES)
    def hand(f):
        return uri(load(f).crop(HAND_BOX).resize((480, 480), Image.LANCZOS), 'JPEG')
    hands = ''.join(f'''<figure class="handpair"><figcaption>{n}</figcaption>
  {shot(hand(fb), f'The Militant, {n}, before: its hands ({cb})', 480, cb)}<span class="ba">before</span>
  {shot(hand(fa), f'The Militant, {n}, after: its hands ({ca})', 480, ca)}<span class="ba">after: both hands on the rifle</span>
</figure>''' for n, cb, fb, ca, fa in HANDS)
    hands_html = f'''<details><summary>Both hands on the rifle, before and after</summary>
  <div class="quad hands">{hands}</div></details>'''
    def crop(f, box):
        return uri(load(f).crop(box).resize((480, 480), Image.LANCZOS), 'JPEG')
    grips = ''.join(f'''<figure class="handpair"><figcaption>{n}</figcaption>
  {shot(crop(fb, GRIP_BOX), f'The Militant, {n}, before: its right hand ({cb})', 480, cb)}<span class="ba">before: at the magazine</span>
  {shot(crop(fa, GRIP_BOX), f'The Militant, {n}, after: its right hand ({ca})', 480, ca)}<span class="ba">after: on the grip</span>
</figure>''' for n, cb, fb, ca, fa in GRIP)
    rifle_cards = ''.join(card(load(f'{RIFLE_LOOKS[0][1]}{ns[0]}.jpg'), name, 'Militant, unaugmented', pick=p,
                               label_code=f'{RIFLE_LOOKS[0][2]}{ns[0]}') for name, ns, p in RIFLE)
    rifle_rows = ''.join(strip([(tile(load(f'{path}{n}.jpg'), PX), look, f'{c}{n}') for (look, path, c), n in zip(RIFLE_LOOKS, ns)],
                               name, f"The Militant's four looks, rifle {name}") for name, ns, _p in RIFLE)
    now_notes = ''.join(f'<li>{n}</li>' for n in NOW_NOTES)
    militant_extra = f'''<ul>{now_notes}</ul>
  <h4>The right hand, before and after</h4>
  <div class="quad hands">{grips}</div>
  <details><summary>The rifle's colours we tried</summary><div class="quad">{rifle_cards}</div>{rifle_rows}</details>
  {hands_html}'''
    d4_ims, d4_rows = [], []
    cards = [card(load('cul6e/C6-N-DS2.jpg'), 'Before the eyes', 'Disciple, unaugmented', label_code='C6-N-DS2')]
    for c, f, cap in DISCIPLE4_BASE:
        im = load(f)
        chosen = c == DISCIPLE4_BASE_PICK
        cards.append(card(im, cap, 'Disciple, unaugmented', pick=chosen, label_code=c))
        if chosen:
            d4_ims.append((c, im, 'Unaugmented', True))
    d4_rows.append(f'''<section class="unit" aria-labelledby="d4-base">
  <div class="unithead"><h3 id="d4-base">Disciple, unaugmented</h3><span class="size">your pick: C6-N-DS4</span></div>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    for key, look, mine, edits in DISCIPLE4:
        title = f'Disciple, {look}'
        cards = [card(Image.open(os.path.join(out, f'inputs_{DISCIPLE4_ROUND}', f'{key}.png')).convert('RGB'),
                      'Our block-out', title, label_code=code(DISCIPLE4_ROUND, None, key))]
        picks = [(code(DISCIPLE4_ROUND, m, key), painting(out, DISCIPLE4_ROUND, m, key), label, m == mine)
                 for m, label in MODELS]
        picks += [(c, load(f), cap, c == mine) for c, f, cap in edits]
        for c, im, label, is_mine in picks:
            if im:
                cards.append(card(im, label + (' · my pick' if is_mine else ''), title, label_code=c))
                if is_mine:
                    d4_ims.append((c, im, f'{look} · my pick', False))
        d4_rows.append(f'''<section class="unit" aria-labelledby="d4-{key}">
  <div class="unithead"><h3 id="d4-{key}">{title}</h3><span class="size">our block-out, both painters{', edits' if edits else ''}</span></div>
  <div class="{'quad' if len(cards) > 3 else 'trio'}">{''.join(cards)}</div>
</section>''')
    strip_im = picks_strip(d4_ims)
    strip_im.save(os.path.join(out, 'disciple_picks_strip.jpg'), quality=90)
    d4_one = (f'<figure class="onestrip"><img src="{uri(strip_im, "JPEG")}" alt="The Disciple\'s four looks side by '
              f'side: ' + ', '.join(f"{c} ({cap.split(' ·')[0]})" for c, _im, cap, _p in d4_ims) +
              f'" width="{strip_im.width}" height="{strip_im.height}"><figcaption>The four looks side by side, at the '
              f'same scale: your pick, then my picks</figcaption></figure>')
    d4_cards = ''.join(card(im, cap, 'Disciple', pick=p, label_code=c) for c, im, cap, p in d4_ims)
    d4_strip = strip([(tile(im, PX), cap.split(' ·')[0], c) for c, im, cap, _p in d4_ims],
                     'The Disciple\'s four looks at game size', 'The Disciple\'s four looks')
    d4_notes = ''.join(f'<li>{n}</li>' for n in DISCIPLE4_NOTES)
    disc_first = []
    disc_tiles = [(tile(pick_im, PX), 'Recruit', PICK[0]), (tile(load('cul4e/C4-N-MI7.jpg'), PX), 'Militant', 'C4-N-MI7'),
                  (tile(load('cul4/gemini-3.1-flash-image_gunner_shoulder_0.jpg'), PX), 'Gunner', 'C4-N-GS')]
    for key, title, sub, chosen in DISCIPLE:
        cards = [card(Image.open(os.path.join(out, f'inputs_{DISCIPLE_ROUND}', f'{key}.png')).convert('RGB'),
                      'Our block-out', title, label_code=code(DISCIPLE_ROUND, None, key))]
        for m, label in MODELS:
            im = painting(out, DISCIPLE_ROUND, m, key)
            if im:
                cards.append(card(im, label, title, pick=m == chosen, label_code=code(DISCIPLE_ROUND, m, key)))
        disc_first.append(f'''<section class="unit" aria-labelledby="d-{key}">
  <div class="unithead"><h3 id="d-{key}">{title}</h3><span class="size">{sub}</span></div>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    disc_edits = []
    for c, f, cap in DISCIPLE_EDITS:
        im = load(f)
        disc_edits.append(card(im, cap, 'Disciple', pick=c == DISCIPLE_PICK, label_code=c))
        disc_tiles.append((tile(im, PX), 'Disciple', c))
    disc_row = strip(disc_tiles, 'At game size, beside the Recruit, the Militant and the Gunner',
                     'The base Recruit, Militant and Gunner, and the Disciple before and after your changes')
    disc_first_notes = ''.join(f'<li>{n}</li>' for n in DISCIPLE_FIRST_NOTES)
    disc_notes = ''.join(f'<li>{n}</li>' for n in DISCIPLE_NOTES)
    looks4 = []
    for unit, opts in LOOKS4:
        ims = [(c, load(f), cap, p) for c, f, cap, p in opts]
        cards = ''.join(card(im, cap, unit, pick=p, label_code=c) for c, im, cap, p in ims)
        row = strip([(tile(im, PX), cap.split(' ·')[0], c) for c, im, cap, _p in ims],
                    f'The {unit}\'s four looks at game size', f'The {unit}\'s four looks')
        looks4.append(f'''<section class="unit" aria-labelledby="l4-{unit.lower()}">
  <div class="unithead"><h3 id="l4-{unit.lower()}">{unit}</h3><span class="size">unaugmented, Constitution, Metabolism, both</span></div>
  <div class="quad">{cards}</div>
  {row}
  {militant_extra if unit == 'Militant' else ''}
</section>''')
    looks4_notes = ''.join(f'<li>{n}</li>' for n in LOOKS4_NOTES)
    looks4_others = ''.join(card(load(f), cap, 'Cults infantry', label_code=c) for c, f, cap in LOOKS4_OTHERS)
    looks4_blocks = ''.join(f'''<figure class="block">{shot(uri(Image.open(os.path.join(out, 'inputs_cul5', f'{u}.png')).convert('RGB').crop((128, 0, 896, 768)).resize((300, 300), Image.LANCZOS), 'JPEG'), f'Our block-out, {n}', 300, code('cul5', None, u))}<figcaption>{n}</figcaption></figure>'''
                            for u, n in (('militant_con', 'Militant, Constitution'), ('militant_met', 'Militant, Metabolism'),
                                         ('militant_both', 'Militant, both'), ('gunner_con', 'Gunner, Constitution'),
                                         ('gunner_met', 'Gunner, Metabolism'), ('gunner_both', 'Gunner, both')))
    aug_blocks = ''.join(f'''<figure class="block">{shot(uri(Image.open(os.path.join(out, 'inputs_cul3', f'{u}.png')).convert('RGB').crop((128, 0, 896, 768)).resize((300, 300), Image.LANCZOS), 'JPEG'), f'Our block-out, {n}', 300, c)}<figcaption>{n}</figcaption></figure>'''
                         for u, n, c in (('recruit_con', 'Constitution', 'C3-B-RC'), ('recruit_met', 'Metabolism', 'C3-B-RM'),
                                         ('recruit_both', 'Both', 'C3-B-RB')))
    pick_notes = ''.join(f'<li>{n}</li>' for n in PICK_NOTES)
    beside = [(Image.open(os.path.join(PREVIEWS, f, 'concept_64px.png')).convert('RGB'), n, c) for c, f, n in OTHERS]
    beside.append((tile(pick_im, PX), 'Recruit', PICK[0]))
    rows = [strip(beside, 'Beside the GDO and Syndicate picks', 'The Peacekeeper, Agent and Guard beside the Recruit')]
    edit_notes = ''.join(f'<li>{n}</li>' for n in EDIT_NOTES)
    units = []
    for key, title, sub, desc in UNITS:
        cards = [card(Image.open(os.path.join(out, INPUTS, f'{key}.png')).convert('RGB'), 'Our block-out', title,
                      label_code=code(ROUND, None, key))]
        for m, label in MODELS:
            im = painting(out, ROUND, m, key)
            if im:
                cards.append(card(im, label + (' · my pick' if (m, key) == MY_PICK else ''), title,
                                  label_code=code(ROUND, m, key)))
        units.append(f'''<section class="unit" aria-labelledby="u-{key}">
  <div class="unithead"><h3 id="u-{key}">{title}</h3><span class="size">{sub}</span></div>
  <p class="desc">{desc}</p>
  <div class="trio">{''.join(cards)}</div>
</section>''')
    notes = ''.join(f'<li>{n}</li>' for n in NOTES)
    html = f'''<title>Cults Infantry Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
<style>
/* A review sheet like the Syndicate's: the ask on top, then one band per variant (block-out and the two
   paintings), game size, notes. Every image carries its code in the corner. Warm sand accent for the Cults. */
:root {{
  --bg: #f1efea; --panel: #ffffff; --fg: #221f1a; --muted: #655e53; --line: #dcd6cb; --accent: #9a5a2a;
  --display: "Chakra Petch", "Segoe UI", system-ui, sans-serif;
  --body: "IBM Plex Sans", "Segoe UI", system-ui, sans-serif;
  --mono: "IBM Plex Mono", ui-monospace, "SFMono-Regular", monospace;
}}
@media (prefers-color-scheme: dark) {{ :root:not([data-theme="light"]) {{
  --bg: #1a1815; --panel: #24211d; --fg: #ebe6dd; --muted: #a59c8e; --line: #3a352e; --accent: #e09a62; color-scheme: dark }} }}
:root[data-theme="dark"] {{ --bg: #1a1815; --panel: #24211d; --fg: #ebe6dd; --muted: #a59c8e; --line: #3a352e; --accent: #e09a62; color-scheme: dark }}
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
.lineups {{ display: grid; grid-template-columns: minmax(0, 560px); gap: 18px; align-items: start }}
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
.picked {{ display: grid; grid-template-columns: minmax(0, 420px) minmax(0, 1fr); gap: 20px; align-items: start }}
details {{ display: grid; gap: 10px }}
summary {{ cursor: pointer; font: 500 .85rem var(--mono); color: var(--muted) }}
.blocks {{ display: flex; flex-wrap: wrap; gap: 12px; margin-top: 10px }}
.block {{ margin: 0; display: grid; gap: 4px; width: min(300px, 100%) }}
.block img {{ width: 100%; height: auto; border-radius: 4px; display: block }}
.block figcaption {{ font: .75rem var(--mono); color: var(--muted) }}
.onestrip {{ margin: 0 0 18px }}
.onestrip img {{ display: block; width: 100%; height: auto; border-radius: 6px }}
.onestrip figcaption {{ font-size: .85rem; color: var(--muted); margin-top: 6px }}
.quad {{ display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px }}
.hands .handpair {{ margin: 0; display: grid; gap: 4px; align-content: start }}
.hands .handpair img {{ width: 100%; height: auto; border-radius: 4px; display: block }}
.hands figcaption {{ font-weight: 600 }}
.ba {{ font: .75rem var(--mono); color: var(--muted); margin-bottom: 6px }}
h4 {{ margin: 18px 0 8px; font-size: .95rem }}
.card {{ margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 12px; display: grid; gap: 10px; min-width: 0; align-content: start }}
.big {{ width: 100%; height: auto; display: block; border-radius: 4px }}
.shot {{ position: relative }}
.code {{ position: absolute; top: 6px; left: 6px; font: 600 .72rem var(--mono); letter-spacing: .03em; color: #fff; background: rgba(14, 12, 10, .78); padding: 1px 6px; border-radius: 4px }}
.small {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: end }}
.small div {{ display: grid; gap: 4px; justify-items: start }}
.small img {{ border-radius: 2px; display: block }}
.small img.px {{ width: 128px; height: 128px; image-rendering: pixelated }}
.small span {{ font: .75rem var(--mono); color: var(--muted) }}
footer {{ color: var(--muted); font-size: .85rem; display: grid; gap: 6px; border-top: 1px solid var(--line); padding-top: 16px }}
code {{ font-family: var(--mono); font-size: .85em }}
@media (max-width: 1100px) {{ .quad {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
@media (max-width: 860px) {{ .trio, .picked {{ grid-template-columns: minmax(0, 1fr) }} }}
@media (max-width: 560px) {{ .quad {{ grid-template-columns: minmax(0, 1fr) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Cults · the Disciple's four looks</p>
    <h1>Cults Infantry Concepts</h1>
    <p>The Disciple's four looks: your C6-N-DS2 with the glowing eyes you asked for, and its Constitution, Metabolism and Both looks, painted over block-outs of the augmented bodies wearing the hood, shawl, bag and staff. Under them, every painting and edit by look; then the Disciple's first round; below, the Militant's and the Gunner's four looks, the weapons round and the Recruit's four looks.</p>
    <p class="muted">Every image has a code in its corner: C2-P-RH is Cults round 2 (round 1 had the Militant), Pro, Recruit with the hood; N is Nano Banana 2, B our block-out; a number after it is an edit of that painting (C2-P-RH1).</p>
    <p class="ask"><b>To answer:</b> C6-N-DS4 is chosen. Are C7-P-DC11 (Constitution, the hood fixed), C7-P-DM1 (Metabolism, now holding the staff) and C7-N-DB (Both) the other three?</p>
  </div>
  <section aria-labelledby="disciple4">
    <h2 id="disciple4">The Disciple's four looks</h2>
    {d4_one}
    <section class="unit" aria-labelledby="d4-picks">
      <div class="unithead"><h3 id="d4-picks">Unaugmented, Constitution, Metabolism, both</h3><span class="size">your pick, then my picks</span></div>
      <div class="quad">{d4_cards}</div>
      {d4_strip}
      <ul>{d4_notes}</ul>
    </section>
    {''.join(d4_rows)}
  </section>
  <section aria-labelledby="disciple">
    <h2 id="disciple">The Disciple</h2>
    <section class="unit" aria-labelledby="d-edits">
      <div class="unithead"><h3 id="d-edits">Your changes: the longer hood, one bag, C6-N-DS's stick</h3><span class="size">Pro edits of C6-N-DS</span></div>
      <div class="quad">{''.join(disc_edits)}</div>
      {disc_row}
      <ul>{disc_notes}</ul>
    </section>
    <details><summary>Round 6 as first painted: three props by both models, and our block-outs</summary>
      {''.join(disc_first)}
      <ul>{disc_first_notes}</ul>
    </details>
  </section>
  <section aria-labelledby="looks4">
    <h2 id="looks4">The Militant's and the Gunner's four looks</h2>
    {''.join(looks4)}
    <ul>{looks4_notes}</ul>
    <details><summary>The other paintings of round 5, and our block-outs</summary><div class="quad">{looks4_others}</div><div class="blocks">{looks4_blocks}</div></details>
  </section>
  <section aria-labelledby="armed" class="unit">
    <h2 id="armed">The weapons, on the base Recruit</h2>
    {''.join(armed)}
    {armed_row}
    <ul>{armed_notes}</ul>
  </section>
  <section aria-labelledby="aug" class="unit">
    <h2 id="aug">How the Recruit changes with augmentation</h2>
    <div class="quad">{four_cards}</div>
    {four_row}
    <ul>{aug_notes}</ul>
  </section>
  <section aria-labelledby="both" class="unit">
    <h2 id="both">Both, remade on your Metabolism pick</h2>
    <div class="trio">{both_cards}</div>
    {both_row}
    <ul>{both_notes}</ul>
    <details><summary>Round 3's first paintings, and our block-outs</summary><div class="quad">{aug_others}</div><div class="blocks">{aug_blocks}</div></details>
  </section>
  <section aria-labelledby="pick" class="unit">
    <h2 id="pick">The base Recruit</h2>
    <div class="picked">{pick_card}<ul>{pick_notes}</ul></div>
  </section>
  <section aria-labelledby="lineup" class="unit">
    <h2 id="lineup">At game size</h2>
    <p class="muted">At 64 px per tile, enlarged to inspect, and under it at true size, as a 1920 px wide screen shows it (28 tiles across), beside the Peacekeeper, Agent and Guard you picked.</p>
    <div class="lineups">{''.join(rows)}</div>
  </section>
  <section aria-labelledby="changes" class="unit">
    <h2 id="changes">Your changes to round 2</h2>
    <p class="muted">Pro edits of round 2's four paintings: no shovel and no sack, the hands wrapped, the patch in player colour.</p>
    <div class="quad">{edit_cards}</div>
    <ul>{edit_notes}</ul>
  </section>
  <section aria-labelledby="round2" class="unit">
    <h2 id="round2">Round 2</h2>
    <p>Your direction: baggy clothes, the trousers above all, a desert feel, rugged and sometimes ripped. The design adds a frail cult member and a worker who gathers crystals, builds and repairs. Two variants of what it wears on its head and shoulders, which is also where the player colour sits, each painted by both image models.</p>
    <p class="muted">{BODY}</p>
  </section>
  {''.join(units)}
  <section aria-labelledby="notes">
    <h2 id="notes">What I saw in round 2</h2>
    <ul>{notes}</ul>
  </section>
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (<code>figures_cul2.py</code>, <code>prompts_cul2/</code>, <code>prompts_cul2e/</code>).</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'cults_infantry.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])

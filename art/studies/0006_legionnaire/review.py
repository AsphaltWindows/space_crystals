"""Study 0006: the Legionnaire's first models (art/assets/sabre_legionnaire, rifle_legionnaire; art/kit/legionnaire.py)
rendered by the Director's render tool and shown as the game draws them (art/tools/model_review.py).

python3 art/studies/0006_legionnaire/review.py SPRITES_DIR OUT.html [ARMOUR_FIGURE.png]
  SPRITES_DIR holds sabre_legionnaire/ and rifle_legionnaire/ as the render tool wrote them; ARMOUR_FIGURE, if given,
  the armour-brightness comparison (the concept tile, the first model, the matched one).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ART, 'tools'))

from model_review import build  # noqa: E402

PREVIEWS = os.path.join(os.path.dirname(ART), 'artifacts', 'art_director', 'previews', 'legionnaire')
ROWS = ['east', 'east-south-east', 'south-east', 'south-south-east', 'south', 'south-south-west', 'south-west',
        'west-south-west', 'west', 'west-north-west', 'north-west', 'north-north-west', 'north', 'north-north-east',
        'north-east', 'east-north-east']
STRIDE = dict(speed=176, cycle=0.5, pattern=[0.4, 0.1, 0.4, 0.1])   # legionnaire_sabre.md, units.md > StrideMovement


def page(sprites, armour=None):
    units = []
    for key, label, concept, code in (('sabre_legionnaire', 'Legionnaire (Sabre)', 'concept', 'L3-N-LC28'),
                                      ('rifle_legionnaire', 'Legionnaire (Rifle)', 'concept_rifle', 'L5-N-LG7')):
        units.append(dict(key=key, label=label, dir=os.path.join(sprites, key), players=['blue', 'red'],
                          concept=os.path.join(PREVIEWS, concept + '.jpg'),
                          concept_tile=os.path.join(PREVIEWS, concept + '_64px.png'), concept_code=code,
                          concept_row=2, run_rows=[0, 2, 4, 12], row_names=ROWS, **STRIDE))
    extras = []
    if armour:
        extras.append(dict(title='Armour brightness', image=armour,
                           text='At game size my first armour came out a fifth brighter than the paintings, though it '
                                'looked right enlarged. I darkened the armour and the suit until the numbers matched.',
                           caption='Facing south-east on dirt, 64 px enlarged 4×: the concept, my first model, the '
                                   'darkened one (used). Top the sabre form, below the rifle form.'))
    return dict(
        title='Colonist Infantry Models', eyebrow='Space Crystals · Art · Models',
        h1='The Colonists\' infantry, modelled',
        lede='The first models made for the game: both forms of the Legionnaire, built in Blender from the concepts '
             'you chose and rendered by the Director\'s render tool. Everything here is drawn the way the game '
             'draws sprites: the player colour tinted in, the ground shadow, 16 facings, the standing pose and the '
             'run on the stride. Once you approve them, they go to the Director as the first unit of the pipeline '
             'test.',
        units=units, notes=NOTES, ask=ASK, extras=extras)


NOTES = [
    'Both forms are one Blender script (<code>art/kit/legionnaire.py</code>): simple shapes on a skeleton, posed by '
    'the script. A change to a shape, a colour or a pose re-renders both forms in about eight minutes. The '
    'skeleton, the standing pose and the run are shared with every other infantry unit (<code>art/kit/biped.py</code>).',
    'Size: 38.5 su to the top of the helmet, in the concepts\' proportions; the tail\'s tip stays inside the 41 su '
    'circle the unit occupies.',
    'Player colour: the shoulder domes and the chest panel, 11 to 19% of the figure depending on the facing (the '
    'concepts about 15 to 17%). The eyes stay pale blue, and the blade and the rifle\'s muzzle violet, for every player.',
    'The run is 8 frames on the stride. The game\'s default stride is uneven (each half second: 40% of the distance, '
    '10%, 40%, 10%), so each foot lands and stays planted through the slow quarter while the body passes over it. It '
    'reads as a run with a slight surge, which is how the game moves the unit. If the design gives the Legionnaire '
    'its own stride, the script re-times it.',
    'The rifle points where the unit faces, so facing south-east it is foreshortened and its violet muzzle is '
    'smaller than in the painting, where it pointed across the picture. Seen from the north, the tail trails toward '
    'the camera and shows below the feet as a thin line.',
    'The game\'s player blue is brighter and more saturated than the concepts\' painted blue, so the domes stand out '
    'more than in the paintings. That colour is the game\'s; if you want it softer, I\'ll ask the Director.',
    'Not made yet: the attack, the death and the swap between the forms. The game doesn\'t draw them yet; they come '
    'when it does.',
]
ASK = ('<b>To answer:</b> are both forms ready to go to the Director as the first unit of the pipeline test, or what '
       'would you change?')

if __name__ == '__main__':
    print(build(page(sys.argv[1], sys.argv[3] if len(sys.argv) > 3 else None), sys.argv[2]))

"""Study 0005 Colonists review page: the Slinger, as a pair (missile form and rifle form).

Round 10 (figures_col10.py, prompts_col10/, edits prompts_col10e/), on top: the Slinger's two forms painted over our
block-outs with the Legionnaire's chosen concept as the look reference (L3-N-LC28 for the missile form, which holsters
the gun the same way; L5-N-LG7 for the rifle form, which holds it the same way), and the rifle form also edited
straight from L5-N-LG7 by adding the launcher and taking the sabre away.

python3 review_sling.py OUT_DIR   (OUT_DIR holds col10/, col10e/, inputs_col10/ and the Legionnaire's col8e/, col9e/;
writes OUT_DIR/colonists_slinger.html)
"""
import os
import sys

from review_col import head_fig, lineup, load, step_fig
from review_r2 import card, shot
from review import uri

HERE = os.path.dirname(os.path.abspath(__file__))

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
    ref = shot(uri(legion[1][1].crop((240, 40, 800, 680)).resize((345, 394)), 'JPEG'), 'The Legionnaire (Rifle), L5-N-LG7: the whole figure',
               345, 'L5-N-LG7')
    html = f'''<title>Colonists Slinger Concepts</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&family=IBM+Plex+Mono:wght@400;500&display=swap">
{css()}
<style>
.headrow.wide {{ grid-template-columns: 7rem repeat(5, minmax(0, 1fr)) }}
@media (max-width: 860px) {{ .headrow.wide {{ grid-template-columns: repeat(2, minmax(0, 1fr)) }} }}
</style>
<main>
  <div class="intro">
    <p class="eyebrow">Study 0005 · Colonists · the Slinger, in pairs</p>
    <h1>Colonists Slinger Concepts</h1>
    <div class="introrow">
      <div class="introtext">
        <p>The Slinger in both its forms, side by side: <b>{PAIR10[0][0]}</b>, the missile form, and <b>{PAIR10[1][0]}</b>, the rifle form. The design asks for the Legionnaire's armour with a missile launcher over the shoulder, and for that launcher to be what tells it from a Legionnaire (Rifle): its angle, and how it sticks out past the shoulder opposite the gun hand. It fires salvos of three missiles, at aircraft only.</p>
        <p class="muted">Every image has a code in its corner: L10-N-SM is Colonists round 10, Nano Banana 2, the Slinger's missile form (SR the rifle form); P is Pro, B our block-out; a number after it is an edit of that painting. L10-P-SM3 is the third edit of L10-P-SM; L5-N-LG10 is an edit of your Legionnaire (Rifle), L5-N-LG7.</p>
        <p class="ask"><b>To answer:</b> {ASK10}</p>
      </div>
      <figure class="ref">
        {ref}
        <figcaption>The look it follows: your Legionnaire (Rifle), L5-N-LG7</figcaption>
      </figure>
    </div>
  </div>
  <section aria-labelledby="pair10">
    <h2 id="pair10">The pair</h2>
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
  <footer>
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (round 10: <code>figures_col10.py</code>, <code>prompts_col10/</code>, edits <code>prompts_col10e/</code>). Sizes are placeholders until the design settles them. The Legionnaire: <a href="https://claude.ai/artifact/1SnsXxrS6dLruT3JMW4CSw">Colonists Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'colonists_slinger.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])

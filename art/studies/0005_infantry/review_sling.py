"""Study 0005 Colonists review page: the Slinger, as a pair (missile form and rifle form).

Round 11 (figures_col11.py, edits prompts_col11e/), on top: the user, on round 10: "less boxy" ("Right now it looks like a
giant boombox"); "when holding the gun it should be just pointing up with a handle up near that shoulder, then when
being used the slinger can pull on the handle allowing him to position and aim the launcher". Round 10's pair edited:
a slim round tube on a hinge behind the left shoulder, upright with the gun, swung forward by its handle to fire. Its
paintings sit 96 px lower in the frame (render.py --lift 8), for the upright tube's headroom.
Round 10 (figures_col10.py, prompts_col10/, edits prompts_col10e/), folded: the Slinger's two forms painted over our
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
    <p class="eyebrow">Study 0005 · Colonists · the Slinger, round 11</p>
    <h1>Colonists Slinger Concepts</h1>
    <div class="introrow">
      <div class="introtext">
        <p>You liked the idea but found the launcher too boxy: "a giant boombox". Now it's a slim, round tube on a hinge behind the left shoulder. While the Slinger holds its gun, the tube stands pointing straight up, its handle up near the shoulder. To fire missiles, it pulls the handle and swings the launcher forward over the shoulder, aiming it with that hand. The pair: <b>{PAIR11[0][0]}</b>, the missile form, and <b>{PAIR11[1][0]}</b>, the rifle form.</p>
        <p class="muted">Every image has a code in its corner: L10-N-SM is Colonists round 10, Nano Banana 2, the Slinger's missile form (SR the rifle form); P is Pro, B our block-out; a number after it is an edit of that painting. L10-P-SM6 is the sixth edit of L10-P-SM; L5-N-LG18 is an edit of your Legionnaire (Rifle), L5-N-LG7, by way of round 10's L5-N-LG10.</p>
        <p class="ask"><b>To answer:</b> {ASK11}</p>
      </div>
      <figure class="ref">
        {ref}
        <figcaption>The look it follows: your Legionnaire (Rifle), L5-N-LG7</figcaption>
      </figure>
    </div>
  </div>
  <section aria-labelledby="pair11">
    <h2 id="pair11">The pair</h2>
    <div class="duo">{pair11_cards}</div>
    <div class="lineups">{pair11_lineups}</div>
  </section>
  <section aria-labelledby="close11">
    <h2 id="close11">Up close: the launcher, round 10 and now</h2>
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
    <p>Concept images are reference only and never ship in the game. Made 2026-12-16 with <code>gemini-3-pro-image</code> and <code>gemini-3.1-flash-image</code> over Blender block-outs; scripts and prompts in <code>art/studies/0005_infantry/</code> (round 11: <code>figures_col11.py</code>, edits <code>prompts_col11e/</code>; round 10: <code>figures_col10.py</code>, <code>prompts_col10/</code>, edits <code>prompts_col10e/</code>). Sizes are placeholders until the design settles them. The Legionnaire: <a href="https://claude.ai/artifact/1SnsXxrS6dLruT3JMW4CSw">Colonists Infantry Concepts</a>.</p>
  </footer>
</main>
'''
    path = os.path.join(out, 'colonists_slinger.html')
    with open(path, 'w') as f:
        f.write(html)
    print(path, len(html) // 1024, 'KB')


if __name__ == '__main__':
    main(sys.argv[1])

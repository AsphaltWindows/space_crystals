"""The surface finish (art/kit/finish.py): shared procedural finishes a build lays on its own materials, in place, so
the model gets the look wherever it is built, the render tool's clean `--factory-startup` scene included.

    M = legionnaire.materials()
    finish.apply(M, finish.COLONIST)        # before the meshes are built or after: the materials change in place

Look: approved by the user on the Legionnaire's render stage (2026-12-22, "Leggionares look good": the 64 and 128 px
sets at 1080p, 1440p and 4K, before beside after; artifacts/art_director/insights.md, "4K is the detail target"). The
amounts are the surface-finish test's (GAIN 2 on KINDS' amounts), with the pearl's base colour x1.05 and the suit's
x0.94 so each material's median holds at native size. At game size the finish changes little: a lit edge, grime in a
crease, a low colour variation; its job is the 128 px set's surfaces and the close-ups. It works with the shape detail
built at 0.5 su or larger (colonist_body's raised panels): the edge wear and the grime are what make those edges read.

Per kind (KINDS), every pattern in object space and in base su (the part's own `scale`: the Colonists' 1.1), so it
moves with each rigid part and holds still across facings and frames; no pattern or noise octave finer than 0.5 su:
- var (amount, size): value noise x(1 +- amount) with features of `size` su (two octaves);
- hue (rgb multiplier a, rgb multiplier b, size): a low-saturation hue mottle between a and b (the pearl's nacre);
- grime (darkest, AO from, distance su): the Ambient Occlusion node (outside, not only-local) darkening creases;
- wear (radius su, tone: a multiplier of the base or an sRGB hex, amount): the Bevel node's normal against the shading
  normal, kept to convex edges by the same AO, broken into 1.5 su patches, toward a lighter tone;
- scuff (size su, roughness up, value up): soft scuff patches (size >= 1 su);
- weave (period su, bump su, roughness +-): a cloth rib, sin x + sin y + sin z;
- gloss (roughness +-, coat roughness +-, size su): patchy gloss;
- sheen (tint hex, amount, thin film nm): toward the tint where the surface turns from the eye; the thin film;
- cloth (sheen weight): the Principled sheen, a soft fabric rim;
- rough (roughness +-, size su): roughness noise alone;
- tone: a multiplier on the base colour (the compensation that holds the median).
The contract (artifacts/director/art/contract.md > Materials): `TeamColor` is the kind 'team': only its roughness and a
faint scuff bump vary, its Base Color stays unlinked (the render tool sets its own). The glows (`geo.light_material`,
`legionnaire.glow_material`) and `TeamColorGlow` are never in a kind map: they keep their own surfaces.

Nothing here reads the scene: only the materials passed in (by their node trees). apply() is idempotent: a finished
material carries the custom property `sc_finish` and is skipped.

Where the call goes: where the model's materials are made, once per model, in the asset's model.py (or the unit
builder it calls), right after the materials and before or after the meshes:

    M = legionnaire.materials()                     # the Slinger: M.update(slinger_launcher.materials())
    finish.apply(M, finish.COLONIST)                # finish.SLINGER, finish.PSION
    colonist_unit.build(sk, M, form='sabre', animate=True)

Not in colonist_unit.build: build() takes M from its caller, the Slinger and the Psion never call it (they build
colonist_body, colonist_helmet and their own parts directly), and in the live scene the caller's M is live.py's shared
`cmp:` set, so a call there would finish every component built in that scene. Note: the assets' model.py files still
call the old kit (legionnaire.build, colonists.slinger, colonists.psion), which make M inside; the call goes in
whichever builder the assets use when they move onto the components. COLONIST is approved (the Legionnaire),
PSION too (the user, 2026-12-22: the Psion's render stage); SLINGER is the render stage's proposal, its launcher
being reworked (aimed up, seated on the shoulder) before it comes back to the user.
"""
import math

GAIN = 2.0           # the approved strength: every kind's amounts x2 (the surface-finish test's)
SU = 1 / 64          # Blender units per su

KINDS = {
    # the Colonists
    'pearl': dict(var=(0.06, 3.0), hue=((1.03, 0.99, 0.992), (0.975, 1.0, 1.03), 2.5),
                  gloss=(0.12, 0.14, 2.0), grime=(0.5, 0.5, 1.5), wear=(0.5, '#f8f6fc', 0.8),
                  sheen=('#c4aee8', 0.45, 300), tone=1.05),
    'suit': dict(var=(0.1, 3.0), grime=(0.4, 0.5, 1.5), weave=(1.0, 0.25, 0.12), cloth=0.15, tone=0.94),
    'glove': dict(var=(0.08, 2.0), grime=(0.45, 0.5, 1.0), wear=(0.5, 1.6, 0.7), gloss=(0.12, 0.0, 1.5)),
    'skin': dict(var=(0.08, 2.5), grime=(0.5, 0.5, 1.0), gloss=(0.1, 0.0, 1.5)),
    'snout': dict(var=(0.07, 2.0), grime=(0.55, 0.5, 0.8)),
    'rim': dict(grime=(0.5, 0.5, 0.8)),
    'gunmetal': dict(var=(0.08, 2.5), grime=(0.4, 0.5, 1.5), wear=(0.5, 1.9, 0.9), scuff=(1.2, 0.18, 0.14)),
    'gunmetal_dark': dict(var=(0.08, 2.5), grime=(0.4, 0.5, 1.5), wear=(0.5, 2.2, 0.9), scuff=(1.2, 0.18, 0.14)),
    'steel': dict(var=(0.06, 2.0), grime=(0.45, 0.5, 1.0), wear=(0.5, 1.7, 0.9), scuff=(1.0, 0.15, 0.1)),
    'team': dict(rough=(0.12, 2.0), scuff=(1.2, 0.18, 0.0)),
    # the Slinger's launcher: its pale silver (the darker parts are gunmetal_dark)
    'chrome': dict(var=(0.05, 3.0), grime=(0.45, 0.5, 1.5), wear=(0.5, 1.15, 0.8), scuff=(1.2, 0.15, 0.0)),
    # the Psion: the satin pearl keeps its satin (roughness 0.5): the pearl's finish with a smaller gloss patching and
    # its coat untouched; the glaive's dark violet shaft
    'pearl_satin': dict(var=(0.06, 3.0), hue=((1.03, 0.99, 0.992), (0.975, 1.0, 1.03), 2.5),
                        gloss=(0.05, 0.0, 2.0), grime=(0.5, 0.5, 1.5), wear=(0.5, '#f8f6fc', 0.8),
                        sheen=('#c4aee8', 0.45, 300), tone=1.05),
    'shaft': dict(var=(0.06, 2.5), grime=(0.5, 0.5, 1.0), scuff=(1.2, 0.12, 0.1)),
}

# The Colonists' materials (kit.legionnaire.materials() keys) by kind. Not listed: the glows, the visor's glass and the
# old kit's materials the components don't use.
COLONIST = {
    'pearl': 'pearl', 'suit_violet': 'suit', 'glove_violet': 'glove', 'skin': 'skin', 'snout': 'snout',
    'visor_rim': 'rim', 'rifle': 'gunmetal', 'rifle_dark': 'gunmetal_dark', 'gun_dark': 'gunmetal_dark',
    'sabre_steel': 'steel', 'team': 'team',
}
# The Slinger: the Colonist's and its launcher's (slinger_launcher.materials(); its glows not listed).
SLINGER = dict(COLONIST, slinger_launcher_chrome='chrome', slinger_launcher_dark='gunmetal_dark')
# The Psion (psion_unit.materials() with the Colonist's it uses). Not listed: the hair and scalp (near-black locks),
# psion_body_step (a drawn shade line), the eyes' and the glaive's lights.
PSION = {
    'psion_body_pearl': 'pearl_satin', 'psion_head_pearl': 'pearl_satin', 'psion_body_skin': 'skin',
    'psion_head_skin': 'skin', 'psion_glaive_shaft': 'shaft', 'suit_violet': 'suit', 'glove_violet': 'glove',
    'gun_dark': 'gunmetal_dark', 'gun': 'gunmetal', 'team': 'team',
}


def _lin(h):
    h = h.lstrip('#')
    return tuple((c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4) for c in
                 (int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)))


def apply(M, kinds=None, scale=1.1, gain=GAIN, extra=None):
    """Finishes the materials of `M` (key -> bpy Material) in place: each key that `kinds` (key -> kind name; COLONIST
    unless given) maps to a kind of KINDS (or of `extra`, kind name -> spec, for a unit's own). `scale`: the model's
    units per base su (the Colonists 1.1, the Syndicate 1.0). Returns the keys finished (a material already finished is
    skipped)."""
    kinds = COLONIST if kinds is None else kinds
    table = dict(KINDS, **(extra or {}))
    done = []
    for key, kind in kinds.items():
        m = M.get(key)
        if m is None or m.get('sc_finish'):
            continue
        finish(m, table[kind], team=kind == 'team', scale=scale, gain=gain)
        m['sc_finish'] = kind
        done.append(key)
    return done


class _G:
    """A small node-graph writer."""

    def __init__(self, nt):
        self.nt = nt
        self.x = -1600

    def node(self, kind, **props):
        n = self.nt.nodes.new(kind)
        for k, v in props.items():
            setattr(n, k, v)
        n.location = (self.x, 300)
        self.x += 30
        return n

    def link(self, a, b):
        self.nt.links.new(a, b)

    def math(self, op, a, b=None):
        n = self.node('ShaderNodeMath', operation=op)
        for i, v in enumerate((a, b)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                n.inputs[i].default_value = v
            else:
                self.link(v, n.inputs[i])
        return n.outputs[0]

    def add(self, a, b):
        return self.math('ADD', a, b)

    def mul(self, a, b):
        return self.math('MULTIPLY', a, b)

    def remap(self, v, f0, f1, t0, t1):
        n = self.node('ShaderNodeMapRange', clamp=True)
        self.link(v, n.inputs[0])
        for i, val in zip((1, 2, 3, 4), (f0, f1, t0, t1)):
            n.inputs[i].default_value = val
        return n.outputs[0]

    def noise(self, p, size, detail=1.0, rough=0.5, distortion=0.0):
        """Gradient noise with features of `size` su; `detail` 1 adds one octave at half the size."""
        n = self.node('ShaderNodeTexNoise')
        self.link(p, n.inputs['Vector'])
        n.inputs['Scale'].default_value = 1.0 / size
        n.inputs['Detail'].default_value = detail
        n.inputs['Roughness'].default_value = rough
        n.inputs['Distortion'].default_value = distortion
        return n.outputs[0]

    def signed(self, p, size, detail=1.0):
        return self.remap(self.noise(p, size, detail), 0.3, 0.7, -1.0, 1.0)

    def vscale(self, v, s):
        n = self.node('ShaderNodeVectorMath', operation='SCALE')
        self.link(v, n.inputs[0])
        if isinstance(s, (int, float)):
            n.inputs['Scale'].default_value = s
        else:
            self.link(s, n.inputs['Scale'])
        return n.outputs[0]

    def vmul(self, v, w):
        n = self.node('ShaderNodeVectorMath', operation='MULTIPLY')
        self.link(v, n.inputs[0])
        if isinstance(w, tuple):
            n.inputs[1].default_value = w
        else:
            self.link(w, n.inputs[1])
        return n.outputs[0]

    def mix(self, fac, a, b):
        n = self.node('ShaderNodeMix', data_type='RGBA', blend_type='MIX', clamp_factor=True)
        if isinstance(fac, (int, float)):
            n.inputs[0].default_value = fac
        else:
            self.link(fac, n.inputs[0])
        for i, v in ((6, a), (7, b)):
            if isinstance(v, tuple):
                n.inputs[i].default_value = tuple(v[:3]) + (1.0,)
            else:
                self.link(v, n.inputs[i])
        return n.outputs[2]


def finish(m, spec, team=False, scale=1.1, gain=GAIN):
    """One material `m` (a Principled BSDF) finished in place by `spec` (a KINDS entry)."""
    k = SU * scale
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    g = _G(nt)
    tc = g.node('ShaderNodeTexCoord')
    p = g.vscale(tc.outputs['Object'], 1.0 / k)              # object space, in base su
    base = tuple(v * spec.get('tone', 1.0) for v in tuple(b.inputs['Base Color'].default_value)[:3])
    r0 = b.inputs['Roughness'].default_value
    colour = g.node('ShaderNodeRGB')
    colour.outputs[0].default_value = base + (1.0,)
    c = colour.outputs[0]
    rough = r0
    ao = None
    if 'grime' in spec or 'wear' in spec:
        aon = g.node('ShaderNodeAmbientOcclusion', samples=16, inside=False, only_local=False)
        aon.inputs['Distance'].default_value = spec.get('grime', (0, 0, 1.0))[2] * k
        ao = aon.outputs['AO']
    if 'var' in spec:
        a, size = spec['var']
        c = g.vscale(c, g.add(g.mul(g.signed(p, size), a * gain), 1.0))
    if 'hue' in spec:
        ta, tb, size = spec['hue']
        ta, tb = (tuple(1 + (v - 1) * gain for v in t) for t in (ta, tb))
        f = g.remap(g.noise(g.vmul(p, (1.0, 1.0, 1.0)), size), 0.35, 0.65, 0.0, 1.0)
        c = g.vmul(c, g.mix(f, ta, tb))
    scuff = None
    if 'scuff' in spec:
        size, dr, dv = spec['scuff']
        dr, dv = dr * gain, dv * gain
        scuff = g.remap(g.noise(p, size, detail=1.0, distortion=0.3), 0.55, 0.72, 0.0, 1.0)
        if dv:
            c = g.vscale(c, g.add(g.mul(scuff, dv), 1.0))
        rough = g.add(g.mul(scuff, dr), rough)
    if 'rough' in spec:
        dr, size = spec['rough']
        rough = g.add(g.mul(g.signed(p, size), dr), rough)
    if 'gloss' in spec:
        dr, dc, size = spec['gloss']
        s = g.signed(g.vmul(p, (1.0, 1.0, 1.0)), size)
        rough = g.add(g.mul(s, dr), rough)
        if dc:
            c0 = b.inputs['Coat Roughness'].default_value
            g.link(g.math('MAXIMUM', g.add(g.mul(s, dc), c0 + dc * 0.5), 0.03), b.inputs['Coat Roughness'])
    if 'sheen' in spec:
        tint, amount, film = spec['sheen']
        lw = g.node('ShaderNodeLayerWeight')
        lw.inputs['Blend'].default_value = 0.35
        f = g.remap(lw.outputs['Facing'], 0.2, 0.85, 0.0, amount)
        c = g.mix(f, c, _lin(tint))
        if film:
            b.inputs['Thin Film Thickness'].default_value = film
            b.inputs['Thin Film IOR'].default_value = 1.45
    if 'cloth' in spec:
        b.inputs['Sheen Weight'].default_value = spec['cloth']
        b.inputs['Sheen Roughness'].default_value = 0.5
        b.inputs['Sheen Tint'].default_value = _lin('#8a7ab8') + (1.0,)
    if 'wear' in spec:
        radius, tone, amount = spec['wear']
        amount = min(1.0, amount * gain)
        bev = g.node('ShaderNodeBevel', samples=8)
        bev.inputs['Radius'].default_value = radius * k
        geo_n = g.node('ShaderNodeNewGeometry')
        dot = g.node('ShaderNodeVectorMath', operation='DOT_PRODUCT')
        g.link(bev.outputs['Normal'], dot.inputs[0])
        g.link(geo_n.outputs['Normal'], dot.inputs[1])
        e = g.remap(dot.outputs['Value'], 0.985, 0.88, 0.0, 1.0)
        convex = g.remap(ao, 0.8, 0.97, 0.0, 1.0)
        patch = g.remap(g.noise(p, 1.5), 0.4, 0.6, 0.35, 1.0)
        w = g.mul(g.mul(e, convex), g.mul(patch, amount))
        wc = _lin(tone) if isinstance(tone, str) else tuple(min(1.0, v * tone) for v in base)
        c = g.mix(w, c, wc)
        rough = g.add(g.mul(w, 0.08), rough)
    if 'grime' in spec:
        dark, a0, _ = spec['grime']
        dark = max(0.15, 1 - (1 - dark) * gain)
        c = g.vscale(c, g.remap(ao, a0, 0.98, dark, 1.0))
    normal = None
    if 'weave' in spec:
        period, height, dr = spec['weave']
        sep = g.node('ShaderNodeSeparateXYZ')
        g.link(p, sep.inputs[0])
        w2 = 2 * math.pi / period
        sx, sy, sz = (g.math('SINE', g.mul(sep.outputs[i], w2)) for i in range(3))
        h = g.add(g.add(sx, sy), sz)                          # -3..3
        normal = g.node('ShaderNodeBump')
        normal.inputs['Strength'].default_value = 1.0
        normal.inputs['Distance'].default_value = height * k / 6.0
        g.link(h, normal.inputs['Height'])
        rough = g.add(g.mul(h, dr / 3.0), rough)
    if scuff is not None and team:                            # the team trims: the scuffs as a faint bump too
        normal = g.node('ShaderNodeBump')
        normal.inputs['Strength'].default_value = 0.4
        normal.inputs['Distance'].default_value = 0.06 * k
        g.link(scuff, normal.inputs['Height'])
    if normal is not None:
        g.link(normal.outputs['Normal'], b.inputs['Normal'])
    if not isinstance(rough, float):
        g.link(g.math('MAXIMUM', g.math('MINIMUM', rough, 1.0), 0.03), b.inputs['Roughness'])
    if team:
        assert not b.inputs['Base Color'].links, 'TeamColor\'s Base Color must stay unlinked'
    else:
        g.link(c, b.inputs['Base Color'])

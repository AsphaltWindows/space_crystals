"""`TeamColor`'s inputs through the tool's material preparation (`render_tool.scene.prepare_materials`; the asset
contract's `TeamColor`): its base colour set to the neutral grey, its normal input (a bump chain), roughness and
metallic kept. Run alone, without rendering:

    blender -b --factory-startup --python tools/render/tests/run.py -- test_materials.py
"""
import unittest

import bpy

from render_tool import scene


class TeamColorInputs(unittest.TestCase):
    """A `TeamColor` material whose Principled BSDF takes its base colour from a node and a bump from a noise texture,
    prepared as a render prepares it. The materials it found are left as they were."""

    @classmethod
    def setUpClass(cls):
        others = list(bpy.data.materials)
        cls.material = bpy.data.materials.new(scene.TEAM_MATERIAL)
        cls.material.use_nodes = True
        nt = cls.material.node_tree
        cls.bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
        cls.bsdf.inputs['Roughness'].default_value = 0.8
        cls.bsdf.inputs['Metallic'].default_value = 0.25
        noise = nt.nodes.new('ShaderNodeTexNoise')
        cls.bump = nt.nodes.new('ShaderNodeBump')
        nt.links.new(noise.outputs['Fac'], cls.bump.inputs['Height'])
        nt.links.new(cls.bump.outputs['Normal'], cls.bsdf.inputs['Normal'])
        colour = nt.nodes.new('ShaderNodeRGB')
        nt.links.new(colour.outputs['Color'], cls.bsdf.inputs['Base Color'])
        scene.prepare_materials(0.5)
        for m in others:
            if m.node_tree is not None:
                for n in [n for n in m.node_tree.nodes if n.name.startswith(scene.PREFIX)]:
                    m.node_tree.nodes.remove(n)

    @classmethod
    def tearDownClass(cls):
        bpy.data.materials.remove(cls.material)

    def test_the_base_colour_is_the_neutral_grey(self):
        inp = self.bsdf.inputs['Base Color']
        self.assertEqual(len(inp.links), 0)
        self.assertEqual(tuple(inp.default_value), (0.5, 0.5, 0.5, 1.0))

    def test_the_normal_keeps_its_bump(self):
        links = self.bsdf.inputs['Normal'].links
        self.assertEqual(len(links), 1)
        self.assertEqual(links[0].from_node, self.bump)

    def test_roughness_and_metallic_are_kept(self):
        self.assertAlmostEqual(self.bsdf.inputs['Roughness'].default_value, 0.8, places=6)
        self.assertAlmostEqual(self.bsdf.inputs['Metallic'].default_value, 0.25, places=6)


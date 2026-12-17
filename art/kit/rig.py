"""The joints a figure is posed and animated by.

A joint is an empty named with a leading `_` (the render tool ignores those: contract > Points), in a parent chain
from the figure's part (`body`). At rest every joint is unturned (its frame is the world's) and sits where the rest
pose puts it; meshes built at rest hang on a joint keeping their place (`attach`). A pose turns joints (quaternions)
and may move the pelvis; `ik` turns a two-segment limb so its end reaches a point, its middle joint bending toward a
pole; `key` keys every joint at a timeline frame, so each rendered frame is exactly the pose computed for it.
"""
import math

import bpy
from mathutils import Matrix, Quaternion, Vector


def update():
    bpy.context.view_layer.update()


def _frame(d, h):
    """An orthonormal frame (columns) from a direction d and an axis h across it."""
    d = d.normalized()
    h = (h - h.dot(d) * d).normalized()
    return Matrix((d, h, d.cross(h))).transposed()


class Skeleton:
    def __init__(self, part, units):
        self.part = part        # the contract's part object (`body`)
        self.u = units
        self.rest = {}          # joint: rest place, world (Blender units)
        self.obj = {}
        self.rest_loc = {}

    def joint(self, name, at, parent=None):
        """A joint at `at` (base su) under `parent` (a joint name; the part when None)."""
        at = self.u.p(at)
        o = bpy.data.objects.new('_' + name, None)
        o.empty_display_size = 0.02
        o.rotation_mode = 'QUATERNION'
        o.parent = self.obj[parent] if parent else self.part
        base = self.rest[parent] if parent else Vector((0.0, 0.0, 0.0))
        o.location = at - base
        bpy.context.scene.collection.objects.link(o)
        self.rest[name], self.obj[name], self.rest_loc[name] = at, o, o.location.copy()
        return o

    def attach(self, obj, name):
        """Hangs a mesh built at rest on joint `name`, keeping its place (call before any pose)."""
        obj.parent = self.obj[name]
        obj.location = -self.rest[name]
        return obj

    def attach_posed(self, obj, name):
        """Hangs an object built where the current pose puts it on joint `name`, keeping its place (a weapon placed
        in the hands of a pose): it follows the joint from there."""
        update()
        obj.parent = self.obj[name]
        obj.matrix_parent_inverse = self.obj[name].matrix_world.inverted()
        return obj

    # -- posing --

    def reset(self):
        for name, o in self.obj.items():
            o.rotation_quaternion = Quaternion()
            o.location = self.rest_loc[name]

    def world(self, name):
        update()
        return self.obj[name].matrix_world.translation.copy()

    def world_rot(self, name):
        update()
        return self.obj[name].matrix_world.to_quaternion()

    def set_world_rot(self, name, q):
        o = self.obj[name]
        update()
        pq = o.parent.matrix_world.to_quaternion()
        o.rotation_quaternion = pq.inverted() @ q

    def turn(self, name, axis, degrees):
        """Turns a joint by `degrees` about a world axis, from where it is turned now."""
        q = Quaternion(Vector(axis).normalized(), math.radians(degrees))
        self.set_world_rot(name, q @ self.world_rot(name))

    def move(self, name, delta):
        """Moves a joint (the pelvis) by `delta` base su from its rest place, in its parent's frame."""
        self.obj[name].location = self.rest_loc[name] + self.u.p(delta)

    def ik(self, a, b, c, target, pole, hinge):
        """Turns joints a and b (hip and knee, shoulder and elbow) so that c (ankle, wrist) reaches `target` (base su),
        b bending toward `pole` (base su). `hinge`: the axis b turns about at rest, world (+Y for a knee bending
        forward, -Y for an elbow bending back, the limb hanging down). Out of reach, the limb stretches toward it."""
        A = self.world(a)
        T, P = self.u.p(target), self.u.p(pole)
        l1 = (self.rest[b] - self.rest[a]).length
        l2 = (self.rest[c] - self.rest[b]).length
        d = T - A
        dist = min(max(d.length, 1e-6), (l1 + l2) * 0.9999)
        u = d.normalized()
        w = P - A
        w = (w - w.dot(u) * u).normalized()
        cos_a = max(-1.0, min(1.0, (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)))
        mid = A + l1 * (cos_a * u + math.sqrt(1 - cos_a * cos_a) * w)
        end = A + dist * u
        h = w.cross(u)
        hinge = Vector(hinge)
        ra = _frame(mid - A, h) @ _frame(self.rest[b] - self.rest[a], hinge).transposed()
        rb = _frame(end - mid, h) @ _frame(self.rest[c] - self.rest[b], hinge).transposed()
        self.set_world_rot(a, ra.to_quaternion())
        self.set_world_rot(b, rb.to_quaternion())

    def key(self, frame):
        for o in self.obj.values():
            o.keyframe_insert('rotation_quaternion', frame=frame)
            o.keyframe_insert('location', frame=frame)

"""The render tool's tests, run inside Blender:

    blender -b --factory-startup --python tools/render/tests/run.py [-- <pattern>]

Discovers every `tests/test_*.py` (or those matching `<pattern>`, such as `test_pure.py`) and runs them
with unittest; Blender exits 1 on any failure or error.
"""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.dirname(HERE)
for path in (TOOL, HERE):
    if path not in sys.path:
        sys.path.insert(0, path)


def main():
    argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    pattern = argv[0] if argv else 'test_*.py'
    suite = unittest.defaultTestLoader.discover(HERE, pattern=pattern, top_level_dir=HERE)
    result = unittest.TextTestRunner(stream=sys.stdout, verbosity=2).run(suite)
    sys.stdout.flush()
    if not result.wasSuccessful():
        sys.exit(1)


main()

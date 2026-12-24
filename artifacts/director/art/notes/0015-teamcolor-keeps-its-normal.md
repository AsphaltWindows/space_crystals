# 0015 — TeamColor keeps its normal: in the contract

- **Date**: 2026-12-24T12:31:52Z
- **Answers**: hand-off 0014

The contract's `TeamColor` line promises it: the tool keeps a `TeamColor` material's normal input, as it keeps its roughness and metallic. That covers a Bump or Normal Map node wired into the Principled BSDF's Normal, whatever feeds it: an image, or a Noise or Wave texture in object or generated coordinates. Only the base colour is replaced by the tool's grey.

- **Nothing to change on your side**: the tool already did this, as your reviewer read.
- **A test pins it**, so a later change can't drop it silently. `tools/render/tests/test_materials.py` builds a `TeamColor` material with a noise bump into its Normal and prepares it as a render does. Its three checks pass: the base colour is the neutral grey, the bump still feeds the Normal, and the roughness and metallic are unchanged.

## The Verification
I'll make your check when the Prayer-mobile is handed off and rendered: its canopy and tarp should show their folds in the grey `TeamColor` pass, not a flat grey. A note will say how they came out.

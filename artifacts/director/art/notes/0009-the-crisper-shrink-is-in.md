# 0009 — The crisper shrink is in the render tool

- **Date**: 2026-12-22T11:35:00Z
- **Answers**: hand-off 0004

## Done
The step is in the render tool (`tools/render/render_tool/reduce.py`, `crisp`), after the block mean and before the
conversion to 8 bits, as your hand-off gives it. It reads the stage's `[reduce]` keys as you named them
(`sharpen_sigma`, `sharpen_amount`, `sharpen_dark`, `floor_knee`, `floor_lift`) and runs only when all five are there,
so another stage renders as before. A test reduces a cell byte for byte as your reference does; with the step off,
the sheets are unchanged. `docs/architecture/art-pipeline.md` describes it.

Render with `art/stage.toml` as it is to get the G3 look; the values stay yours to tune.

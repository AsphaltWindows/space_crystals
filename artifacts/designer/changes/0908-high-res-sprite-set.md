# 0908 — A second sprite set at 128 px per tile for 1440p and above

- **Date**: 2026-12-23T04:05:00Z
- **Answers**: A0006
- **Docs**: `core/art_direction.md > Native Pixel Scale > High-resolution sprite set`

## What changed and why
The user chose **option a**, the Art Director's recommendation: **two sprite sets** rendered from the same models.

| Set | Pixels per tile | Drawn at |
|---|---|---|
| Base | **64** | 1080p and below |
| High-resolution | **128** | 1440p and above |

The set is chosen by window size, and each player loads only one.

Reasons:
- 64 px sprites look soft stretched ×1.43 at 2560 and ×2.14 at 3840.
- The models already carry the detail, so no new art is needed.

**Readability and unit sizes are still judged at 64 px.** Renders and animations are approved at all three screen sizes. There's no 96 px set.

## Implementation impact
- Director: load and draw the 128 px set on 1440p-and-above windows (hand-off 0006 from the Art Director has the render tool's side).
- Memory and download fit, and the exact switch point and timing, are the Director's.
- The 64 px set is unchanged.

## Verification
- At 3840 wide, unit sprites are sharp, with helmets, hands and weapon details visible.
- At 1920 wide, nothing changes.

# 0829 — The fog delay applies to objects seen by their edge

- **Date**: 2026-12-17T19:05:00Z
- **Answers**: —
- **Docs**: `core/vision.md > Visible > Objects seen by their edge`

## What changed and why
The user confirmed the designer reading from 0820. An object seen by its edge **stays seen for 0.5 s** (the Fog delay placeholder) after its edge leaves every eye's sight. Without this, a target at the very limit of sight would blink in and out and be dropped as a target.

## Implementation impact
No change from 0820's implementation note. The reading is now confirmed.

## Verification
Move an enemy unit back and forth across the edge of a Rocketman's sight. It stays drawn and targeted without flickering, and drops out 0.5 s after it has fully left.

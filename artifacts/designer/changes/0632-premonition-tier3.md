# 0632 — Premonition requires a Tier 3 Tunnel

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/null_chamber.md > Research > Premonition, Urgency, Panel`

## What changed and why
The user: **Premonition** (unlocks Insight's damage reduction) requires a **Tier 3 Tunnel**. **Urgency** needs nothing beyond the Null Chamber (only Premonition was given an extra requirement).

## Implementation impact
- Replaces 0630/0631's "none beyond the Null Chamber (designer reading)".
- Premonition is greyed "Requires a Tier 3 Tunnel" until a Tunnel finishes upgrading to Tier 3 (an upgrade in progress doesn't count); checked only when queued.

## Verification
- With a Null Chamber and only Tier 1–2 Tunnels: Urgency can be queued, Premonition is greyed with the reason; after a Tier 3 upgrade finishes, Premonition can be queued.

# 0614 — Grenade throw command indicator

- **Date**: 2026-12-14T09:45:00Z
- **Answers**: Q0260
- **Docs**: `systems/controls/hud.md > CommandIndicators > Indicator assignments`

## What changed and why
(user, option a) A thrown grenade ability (Sonic Grenade, EMP Grenade) shows a **Location** indicator at the aimed spot, **red**, as AttackGround: it is a hostile act aimed at a spot.

## Implementation impact
- Changes the client's placeholder (green) to red, for both grenades.

## Verification
- Order a Sonic or EMP Grenade throw: a red location marker appears at the clicked spot, as for Attack Ground.

# 0513 — Unarmed Specter with no Tier 3 Tunnel: Attack and Attack Ground are refused when given

- **Date**: 2026-11-29T12:10:00-05:00
- **Answers**: Q0225 (clarifies 0510)
- **Docs**: `factions/syndicate/units/specter.md > Attack orders and ammo` ("With no Tier 3 Tunnel")

## What changed and why
The user chose option 1, as built. An Attack or Attack Ground given to an unarmed Specter with no Tier 3 Tunnel is **refused when given**, with the no-ammo feedback, and its current orders go on. An order Shift-queued earlier, while it could still re-arm, is **dropped when its turn comes**, and the Specter goes on to its next order.

This corrects 0510's "the order is dropped" for this case.

## Implementation impact
None.

## Verification
- **Plain order:** with no Tier 3 Tunnel, give an unarmed, moving Specter an Attack. You get the refusal, and it keeps moving.
- **Queued order:** queue an Attack while a Tier 3 Tunnel stands, then destroy the Tunnel. The Attack is skipped when its turn comes.

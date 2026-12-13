# 0595 — Career Campus: Shield Training gates the Peacekeeper's Riot Shield

- **Date**: 2026-12-13T12:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/career_campus.md > Research` (new: Shield Training, Panel); `factions/gdo/units/peacekeeper.md > Riot Shield (toggled ability)` (Tech gate), `> Research upgrades`; READMEs

## What changed and why
(user) The Career Campus researches one-off technologies for GDO personnel. The first is **Shield Training** (user's name): the Peacekeeper's **Riot Shield is now tech-gated** and can only be raised once Shield Training is researched. The user may later turn it into a damage-reduction buff instead, depending on balance; for now it is the unlock.

## Implementation impact
- **Changes existing behaviour**: the Riot Shield is no longer available from the start. Raise Shield is greyed "Requires Shield Training" until researched (core/tech_and_research.md > Tech Gates); then it works for all Peacekeepers, existing and new.
- Gate checked at each press (designer reading); research is permanent, so it never turns off again.
- New Career Campus panel: Q Shield Training, X Cancel Upgrade; queue 5 (designer readings).
- Placeholder: 150 Space Crystals + 4 Supplies, 960 frames (60 s).
- More Career Campus technologies may follow (in progress).

## Verification
- New game: a Peacekeeper's R (Raise Shield) is greyed with "Requires Shield Training"; pressing it does nothing but the unavailable feedback.
- Build a Career Campus, research Shield Training (Supplies deducted): existing Peacekeepers can now raise the shield; the Q button disappears.
- Cancel during research refunds 150 SC + 4 Supplies.

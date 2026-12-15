# Q0265 — A queued one-off's button: greyed or gone?

- **Date**: 2026-12-14T22:17:06-05:00
- **Blocking**: no — proceeding on assumption: every faction's one-offs keep the client's present behaviour, as the GDO's panels describe it: greyed (in progress) while queued or being researched, gone once researched.
- **Docs**: `factions/gdo/structures/{propulsion_labs,advanced_mechanics,career_campus}.md` (their Panels: "greyed while queued or in progress; gone once researched"); `factions/syndicate/structures/{null_chamber,orbital_command}.md`, `factions/cults/structures/{gunworks,grease_pit,scrap_hangar}.md` and the Colonists' research buildings (their Panels: "gone while queued and once researched"); `core/tech_and_research.md > Research` (rule 4, No duplicates).

## Question
While a one-off technology is queued or being researched, should its research button stay on the building's panel greyed, or be gone? Is it one rule for every faction?

## Context
Research panels are built for the GDO, the Syndicate and the Cults, and the Colonists' are next. The client handles every faction's one-offs the same way: the button is greyed as in progress while the one-off is queued or under research, and gone once it is researched. The GDO's panel docs say exactly that. The Syndicate's, the Cults' and the Colonists' docs say instead that the button is gone while queued. Level lines are consistent everywhere: the next level's button is greyed while the previous level is queued or in progress, so this question concerns one-offs only.

## Options
1. **Greyed, for every faction** (the GDO's wording, and what the client does today). The player can see on the building's own panel what is under way. No code change; the other factions' panel docs would be reworded.
2. **Gone, for every faction.** The button disappears when the one-off is queued; the queue shows it, and cancelling brings the button back. This is a client change for every faction's one-offs, and the GDO's docs would be reworded.
3. **Per faction, as the docs say now.** The client needs a per-faction (or per-building) rule for the same button.

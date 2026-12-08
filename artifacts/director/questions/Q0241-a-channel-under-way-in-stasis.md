# Q0241 — A Disciple put in stasis while channelling Shroud

- **Date**: 2026-12-07T22:10:00-05:00
- **Blocking**: no. The rest of "Frozen in time" goes ahead (M7a-3, M7a-4); the channel's case waits for the answer and is built last.
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield` (Frozen in time; Energy in stasis); `systems/mechanics/energy_and_effects.md > Cast archetypes > Channel`; `factions/cults/units/disciple.md > Shroud`

## Question
A Shield Battery's Stasis Shield is cast on an enemy Disciple while it channels Shroud. What happens to the channel and its cloud for the stasis's 8 seconds, and after?

## Context
I'm building Stasis's "frozen in time" for every unit (Stasis takes any unit, own or enemy, so Colonists against Cults meets this case). The Stasis Shield's doc gives two rules near it:
- **Frozen in time:** "any attack sequence or ability under way ... stops where it is and resumes after".
- **Energy in stasis** (Q0234): a **drain toggle** that is on "stays on but is paused: no drain and no effect on others until stasis ends, then it resumes".

A Channel is close to a drain toggle (energy drains to keep an effect going), but Shroud's effect is a cloud that absorbs and later releases damage, and the docs say how it lingers and releases only when the channel ends or clouds change. Neither rule says which applies to a channel, or what the cloud does.

## Options
1. **Paused like a drain toggle (my working assumption):** no drain and no cloud while in stasis. The cloud acts as at a channel's end: it lingers 1.5 s where it was, then vanishes and releases its buffer. When stasis ends the channel goes on, with a new cloud, and the drain resumes. The channel's other rules are unchanged (a Stop during stasis would be held and end it afterwards).
2. **Frozen as it is:** the cloud stays for the whole stasis and keeps absorbing, its buffer kept, but no energy drains. The channel goes on unchanged afterwards. The cloud outlives what its energy pays for.
3. **Stasis ends the channel,** as a cancel does: the cloud lingers 1.5 s and vanishes. Nothing resumes, and the player must press R again after the stasis.

Implementation: all three are cheap. Option 1 reuses the channel's end path for the cloud and its start path for the resume. Option 2 only skips the drain. Option 3 runs the cancel path once at the cast.

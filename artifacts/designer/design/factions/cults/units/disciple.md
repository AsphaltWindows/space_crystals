# Disciple

(Renamed from "Acolyte", user, 2026-11-26: a name designating a higher rank.)

The Cults' spell caster (spells: Shroud, Mirage), trained from a single Recruit at the Cathedral. Ties into the Cults lore of figures who rise by consuming Space Crystals. Infantry — can be augmented at the Altar.

**Role intent** (user, 2026-12-16): it is there to **help deliver your troops into battle safely**. It **protects them with the Shroud against heavy damage**.

**Gameplay uses** (user, 2026-12-16):
- **A chain of Disciples advances an army.** The Disciple **can't move while channelling** (kept as written: Shroud). An army moves forward under a **chain of Disciples**, whose clouds connect into one Shroud (clouds touching or overlapping share one buffer). Designer arithmetic: with a cloud radius of 3 grid units, Disciples up to 6 grid units apart (centre to centre) give connected clouds. Designer reading, to confirm: Disciples at the back stop channelling and move to the front, so the chain leapfrogs forward. So Disciples are fielded **in numbers**, not one per army.
- **Empowerment sustains Shrouds** (user, 2026-12-16): the Shrine's **Empowerment** (factions/cults/structures/shrine.md) is **expected to be used to help sustain Shrouds**: it **helps Disciples regain energy faster**, **not** to keep a Shroud going indefinitely (user, 2026-12-16). The Shroud's energy numbers **seem alright for now** (user): a full Disciple channels about **44 s**, or about **55 s** with Fervor's 250 energy (the user finds that "quite a lot"); a fresh one, with 50 energy, about 11 s. Designer arithmetic, placeholders: under Empowerment (+1 energy per second for 20 s) the net drain falls from 4.5 to **3.5 per second**, so one cast gives each Disciple in its circle about 20 energy, or about **4.4 s** more Shroud.

**Lore / theme** (user, 2026-12-16; **lore, not its gameplay use**):
- **The player is the leader.** When playing the Cults, the player is the leader, and **Disciples are the leader's disciples**.
- **How one becomes a Disciple**: by **communing with the leader** and **engaging in crystal consumption** (the Cults lore of figures who rise by consuming Space Crystals). Sometimes it happens **during the merger of two cults**; sometimes the leader **promotes a loyal, promising officer**. In play it is trained from one Recruit at the Cathedral (above).
- **The substance**: Disciples **carry around a substance** which they use to create **illusions** (Mirage) and the **Shroud**, a **sandstorm-like phenomenon**. So the Shroud cloud reads as a sandstorm (designer reading of how the cloud looks, to confirm), and Mirage comes from the same substance.
- **Look**: **concept art exists** (user, 2026-12-16), held by the Art Director (artifacts/art_director/style_guide.md: the hood and shawl in player colour).

## Entity Type - Unit
## Faction - TheCults
## Trained at - Cathedral (consumes 1 Recruit; Unit Control cost 1)

## Energy
Uses **Energy, Casts and Timed Effects** (systems/mechanics/energy_and_effects.md): an energy pool; **Shroud** is a **Channel**, **Mirage** an **Instant cast** (Shift-queueable). The Disciple has its own energy pool, which it spends on its spells. It regenerates naturally over time (values in Placeholder stats below). The Shrine's energy regeneration ability temporarily increases this rate.

## Spells

### Shroud
(Named by the user, 2026-11-26; briefly "Shared Burden".)
(user, 2026-11-26) A **channeling** spell: while the Disciple channels it, its energy **drains gradually**, and it creates a **cloud**.
- **Damage spreading**: every attack against a unit standing **under the cloud** has its damage **converted to area (AoE) damage**, spread across the **whole area of all clouds contiguously connected** to the cloud the attacked unit stands under. Each object under that combined cloud takes its share under the normal AoE rules (systems/combat.md > AoEDamage: share = damage × its overlap area / the area).
- **The cloud is centered on the Disciple** (user, 2026-11-26). The Disciple **can't move while channeling**.
- **It affects every ground object under it** (user, 2026-11-26): **ground units and buildings**, whoever owns them, **not air units**. **All anti-ground damage** landing on objects under the cloud, single-target and area alike, is **absorbed and redistributed** over the connected cloud (likely through a damage buffer; mechanism being designed).
- **Modifiers** (user, 2026-11-26): each receiver's share from a release is treated like any damage it receives: its own pre-armor reductions, armor and minimum damage apply as always (systems/combat.md > DamageModifierOrder), but **not directional armor**: a release has no direction (user, 2026-11-26; Q0113).
- **The cloud lingers** (user, 2026-11-27): when the channel ends, by the Disciple's death or for any other reason, the cloud **stays for 1.5 s (24 frames, placeholder)** and keeps absorbing as usual. It stays **where it was** (designer's reading: the Disciple may walk away meanwhile). When it vanishes, its buffer is released as below.
- **When the cloud changes** (user, 2026-11-26; lingering added 2026-11-27): if a cloud **vanishes** (at the end of its linger) or the connected cloud splits, the buffer is **released immediately** over the cloud as it was. **When clouds join** (e.g. a new cloud forms between two others; user, 2026-11-26; Q0113), each joining cloud **releases its buffer immediately** over its own area as it was, and the joined cloud then **starts buffering together** with a fresh buffer.
- **What ends the channel** (user, 2026-11-26, corrected): only the Disciple's **death**, a **cancel** command (Stop, **casting Mirage** (user, 2026-11-27), or any other order **given without Shift**; a Shift-queued order waits and runs when the channel ends, as for every queued order, systems/controls/commands.md > Unit Command; Q0171), or running **out of energy**, or being put in **stasis** by a Colonists Stasis Shield (user, 2026-12-07; Q0241: it breaks the channel; nothing resumes after). Taking damage does **not** end it.
- Contiguous clouds merge for this purpose: **all contiguously connected clouds share one damage buffer** (user, 2026-11-26), and it is spread over their whole combined area. Clouds are connected when their circles **touch or overlap** (user, 2026-11-26; Q0113); a connected cloud is simply one cloud.
- **Under the cloud** (user, 2026-11-26; Q0113): an object is under a cloud when its **centre** is inside the cloud's area (this decides whose damage is absorbed and which attackers fire from under it). Shares of a release still go by overlap area.
- **Underground objects are affected** (user, 2026-11-26; Q0113): Syndicate units underground, expansions and lowered turrets under a cloud are protected like ground objects, and take their share of releases, as ground area damage hits them (Q0071).
- **Reveals** (user, 2026-11-27; Q0143): an absorbed hit **reveals its attacker as if it had landed**, to the owner of the object it was aimed at (core/vision.md > Attacks from outside vision): if it's your unit being shot at, you see the attacker. The later release reveals nobody.
- **Who sees it** (user, 2026-11-26; Q0113): the cloud is shown to **every player**, over the tiles that are Visible to them, so its edge can be seen even when the Disciple can't (core/vision.md, as for shots).
- **Attackers under the cloud do full damage** (user, 2026-11-26): an attack fired by a unit standing **under the cloud** is not absorbed; it hits normally. Designer's reading: under the same connected cloud as its target, so units fighting inside the cloud (e.g. melee) deal full damage to each other, while fire from outside is spread.
- **The buffer** (user, 2026-11-26): anti-ground damage aimed at objects under the cloud goes into the shared buffer instead of hitting its target. The buffer is released **0.5 s (8 frames), placeholder, after the first hit it absorbs** (each connected cloud keeps its own timer; user, 2026-11-26; Q0113), as **one area hit over the whole connected cloud**, and empties; the next absorbed hit starts the timer again. Each ground object under it takes its share by **overlap area** (systems/combat.md > AoEDamage), with armor applied once per release; the share falling on empty cloud area is **lost**. So sparse clouds absorb much of the damage, and crowded ones little.

### Mirage
(Named by the user, 2026-11-27.)
(user, 2026-11-27) An **instant** spell: the Disciple creates **4 illusions** of itself (**Copy** archetype, systems/mechanics/spawned_objects.md).
- **Where**: one on each side of the Disciple, **north, east, south and west**; the Disciple stays where it is. A blocked spot puts that illusion at the **nearest free spot**.
- **Health**: each illusion starts with the Disciple's **current HP**, and has its MaxHP and speed (augmentations included; designer's default, confirmed by the user). Illusions can't be augmented at the Altar themselves. **Buffs are copied** (user, 2026-11-27; Q0188): each timed buff the parent has at the cast (e.g. Inspire, a Shrine's regeneration) is copied to every illusion **for the time it has left**, so they keep matching it.
- **Double damage**: illusions take **double damage from all sources** (Shroud releases included).
- **Seen by enemies**: exactly like a Disciple, on the map and when selected; enemies can't tell them apart.
- **Energy shown** (user, 2026-11-27; Q0185): an illusion's energy bar and InfoPanel always show its **parent's current energy**, live (it drains when the parent channels, regenerates with it). Illusions have no energy of their own.
- **Seen by the owner**: they **look different on the screen**, and their name reads **"Disciple (illusion)"**.
- **Control**: the owner commands them as **normal units**. They use **no Unit Control**.
- **Sight**: they have the Disciple's **SightRange**, so they can scout.
- **No spells**: illusions can't cast.
- **Shroud mirroring**: when the parent Disciple **starts channelling Shroud**, its illusions **play the same channelling animation**, but make **no cloud** (so a watching enemy can tell which one is real while it channels). Each illusion's animation can be **cancelled individually** (as the channel: Stop or another order); all of them stop when the parent's channel ends. An illusion that is moving or busy when the parent starts channelling stops and plays the animation too (designer's reading).
- **Garrison**: illusions may enter a Garrison, but **don't fire** from it, as Disciples don't (user, 2026-11-27; factions/cults/structures/garrison.md).
- **Other effects**: the Shrine's Perseverance works on them (they are own Cults infantry).
- **How illusions end**: an illusion lasts until it **dies**, its **parent dies**, or the parent **casts Mirage again** (the old set vanishes and a new set of 4 appears; a Disciple never has more than one set). An illusion inside a Garrison when it ends simply vanishes.
- **Casting it cancels Shroud**: casting Mirage ends the Disciple's channel (the cloud then lingers as usual).
- **Shift-queueing** (user, 2026-11-27; Q0188): **Shift+F** adds Mirage to the order queue as a step, e.g. a Move then a Shift-queued Mirage casts on arrival. When its turn comes it casts if there is enough energy, else it is dropped with the usual refusal feedback. Behind a Shroud channel it would wait for the channel to end, which only happens by running out of energy (a Shift-queued order doesn't end it), so in practice it is cast from Shroud with plain F.

Numbers: see Placeholder stats below.

**Placeholder stats** (designer, 2026-11-26, at the user's request: provisional numbers so the Director can implement; tune in the numbers pass):
## UnitBase - LightInfantry
## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 45 (user, 2026-12-14; was 40: room for augmentation Level 3's −4 Constitution: factions/cults/augmentation.md)
## PointArmor - 0
## FullArmor - 0
## SightRange - 6 grid units
## Groupable - false (user, 2026-11-26; Q0112: each R press starts one Disciple's channel; Tab to the next)
## UnitBaseAttributes[LightInfantry]: as the Militant (TurnRate 90°/frame and the default stride (StrideMovement, 2026-12-15), MaxSpeed **144 su/s** (the Militant's: Cults infantry share one speed, all but the Gunner: user, 2026-12-15; value user, 2026-12-16), RuggedTerrainDefenseBonus 50%)
## TurretAttributes - None
## AttackAttributes - None (placeholder: no weapon; for Augmentation it is **armed**, i.e. it gets only the MaxHP and speed parts of increments. To confirm with the user.)
## Energy - MaxEnergy 200 (**250** with Fervor, Temple one-off, user 2026-12-14: factions/cults/structures/temple.md > Fervor); starts at 50; regenerates **0.75 per second** (user, 2026-12-23: the same for every energy user, systems/mechanics/energy_and_effects.md > Energy pools; was 0.5) (**0.9375** with Fervor (user, 2026-12-16: max-energy upgrades raise regeneration by the same 25%: systems/mechanics/energy_and_effects.md > Energy pools))
## Shroud numbers - cloud radius **3 grid units** around the Disciple; drains **5 energy per second**; its **own regeneration continues while channelling** (user, 2026-11-26; Q0113), so the net drain is **4.25/s**, about **47 s** from full (with the 0.75 regeneration, 2026-12-23; was 4.5/s, about 44 s, at 0.5); needs at least **10 energy** to start; hotkey **R** (R starts the channel; Stop or another order cancels it; Q0112: R, as the other units that add an ability to the combat panel; Q stays Move)
## Cost - Cathedral: 1 Recruit, 75 Space Crystals, **5 s** (user, 2026-12-17; was 320 frames, 20 s; the price is kept for playtesting)
## Mirage numbers - **25 energy** (user, 2026-12-16; was 50, designer placeholder); illusions appear **1 grid unit** from the Disciple's centre (centre to centre); hotkey **F** (designer placeholders, 2026-11-27; W is the panel's Reverse slot)
## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Shroud** and **F: Mirage**

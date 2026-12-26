# Q0353 — The verb on a production button: "Build", "Train", or each faction's own

- **Date**: 2026-12-26T10:16:41-05:00
- **Blocking**: no. Proceeding on the assumption that the build keeps "Train <unit>" on every production button until this is settled.
- **Docs**: `factions/gdo/economy.md > SupplyTower` (Q: Build Skyhauler); `factions/gdo/structures/barracks.md` (Q: Build Peacekeeper, …); `factions/gdo/structures/defense_system.md` (Q: Build Missile Turret); `factions/syndicate/structures/hideout.md` (Q: Build Agent, …); `factions/cults/structures/armory.md` (Q: Train Militant, W: Train Gunner); the Colonists' portals (`factions/colonists/structures/`) give no verb.

## Question
What verb does a production button's name use: one verb for every faction, or each faction's own as the docs write it?

## Context
Change 1157's Verification says the Supply Tower's button reads "Build Skyhauler". The game names every production button "Train <unit>": the Barracks' Peacekeeper, the Hideout's Agent, the Robo Portal's Drone and the Supply Tower's Skyhauler alike. The hint's name shows when the player points at the button, and the playtest controls page lists it.

The docs write the verb by producer:
- **"Build"**: the GDO's Barracks, Supply Tower and Defense System, and the Syndicate's Hideout. "Build" is also the construction buttons' verb (Q: Build Extraction Plate, W: Build Tunnel).
- **"Train"**: the Cults' Armory, and the Cathedral, Junkyard and Airstrip panels built like it.
- **None**: the GDO's Factory and Airfield, and the Colonists' portals.

## Options
- **(a) "Build" everywhere**: one verb, the docs' most common one. A production button and a construction button read alike ("Build Peacekeeper", "Build Supply Tower"). The Cults' Armory changes from the docs' "Train".
- **(b) Each faction's own, as written**: "Build" for the GDO and the Syndicate, "Train" for the Cults, and a verb for the Colonists' portals (perhaps "Warp" or "Build"). Each faction's panel follows its doc; the client keeps a verb per faction.
- **(c) "Train" everywhere, as built**: the GDO, Syndicate and Skyhauler docs change to "Train".

Whichever is chosen, the change in the build is small: one label, the tests and snapshot that name it, and the regenerated playtest controls page.

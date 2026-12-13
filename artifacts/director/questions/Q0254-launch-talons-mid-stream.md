# Q0254 — Launch Talons: Talons that board during the stream, and an enemy target gone mid-stream

- **Date**: 2026-12-13T00:40:00Z
- **Blocking**: no — proceeding on the assumptions below (M8-CA1b, Launch Talons)
- **Docs**: `factions/colonists/units/carrier.md > Launch Talons`, `> Carrying Talons` (Full), `> Rally into the Carrier`

## Question
1. While a Carrier is launching (its Talons coming out one every 8 frames), a Talon can board it: a Talon that was following the full Carrier takes the place the first launched Talon freed, or a Star Portal rallied on the Carrier puts a new Talon aboard. Is that Talon launched in the same stream, or does it stay aboard?
2. Launch Talons on an enemy: if that enemy dies or leaves the player's sight before every Talon is out, what order do the Talons still to come out get?

## Context
The doc says every Talon aboard is launched, in a quick stream, each coming out with the order from the click (Attack an enemy; Attack-move a location). It doesn't say whether "aboard" means aboard when the launch starts or aboard until the Carrier is empty. Followers boarding into freed places make the difference real: with a full Carrier and two followers, a launch either sends out six (the two followers end up aboard) or eight.

For the enemy: the click's target can be gone 0.5 to 3 s later, while Talons are still coming out.

## Options
1. (a) **The Talons aboard when the launch starts** (assumed): a Talon boarding mid-stream stays aboard, for the next launch. (b) **Every Talon until the Carrier is empty**, newcomers included: one launch also sends out the followers that board into freed places, and a rallied Talon arriving mid-stream.
2. (a) **Attack-move to where the enemy was last seen** (assumed), as a rally point on an enemy unit that leaves sight becomes a ground rally there (`systems/controls/interface.md > Rally points on enemy objects`). (b) **The Attack order as clicked**: the Talons come out, find the target gone, and idle by the Carrier. (c) The launch stops and the rest stay aboard.

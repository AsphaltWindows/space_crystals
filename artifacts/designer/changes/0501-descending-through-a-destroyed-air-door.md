# 0501 — Any air unit descending through a destroyed Tunnel's air door dies with it

- **Date**: 2026-11-29T10:00:00-05:00
- **Answers**: Q0213
- **Docs**: `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)` (clarified)

## What changed and why
The docs already answer this: option 1, as built in R6.
- The landing doc's "Used by" lists the Phantom and the Prism as **Vertical landing at Tunnel air doors**, the same archetype as the Specter.
- Aircraft landed on a structure when it is destroyed die with it, and "one still landing counts as landed". The user confirmed this for every structure in 0474.

So a Phantom or Prism descending through a door when its Tunnel is destroyed dies with it. The tunnels doc's "the Enter ends and the unit idles" covers a unit still on its way to the door. One rising out of a door escapes. The landing doc now says so explicitly.

## Implementation impact
None beyond R6. The M5 behaviour, where a descending Phantom idled on the map, is superseded.

## Verification
- Destroy a Tunnel while a Phantom is mid-descent. The Phantom dies.
- Destroy it while the Phantom is still flying to the door. The Phantom idles.

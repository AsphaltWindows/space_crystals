# Q0323 — The Prayer-mobile moves "as the Seeker": which values, now that the Seeker's changed?

- **Date**: 2026-12-23T00:15:00Z
- **Blocking**: no. Proceeding on the values built so far: MinimumTurnRadius 64 su, ForwardAcceleration and
  braking 256 su/s², ReverseMaxSpeed 48 su/s, ReverseAcceleration 128 su/s², ForwardMaxSpeed 96 su/s.
- **Docs**: `factions/cults/units/prayer_mobile.md` (Placeholder stats), `factions/cults/units/seeker.md`
  (FixedTurnRadiusMovement), `systems/units.md > Light vehicle relationships`

## Question
The Prayer-mobile's stats say FixedTurnRadiusMovement as the Seeker, but ForwardMaxSpeed 6 su/frame (96 su/s).
The Seeker's movement changed (changes 0881 and 0883), and copied as written it gives the Prayer-mobile a reverse
speed of 256 su/s, faster than its 96 su/s forward. Which values should it have?

## Context
While building the light vehicles' new numbers. The Prayer-mobile was built with the Seeker's movement as it then
stood: turning radius 64 su, acceleration and braking 256 su/s², reverse 48 su/s at 128 su/s². The Seeker's are now
72 su, 288 su/s² acceleration, 480 su/s² braking, reverse 256 su/s at 384 su/s². No change entry mentions the
Prayer-mobile, so for now it keeps the values it was built with.

## Options
- **The Seeker's except both speeds**: radius 72 su, acceleration 288, braking 480, reverse acceleration 384 su/s²,
  ForwardMaxSpeed 96 su/s, and a ReverseMaxSpeed of its own (for example 85 su/s, the Seeker's reverse-to-forward
  ratio, or 48 su/s as built).
- **Its own values, as built** (above): the "as the Seeker" wording goes.
- **The Seeker's in full but ForwardMaxSpeed**: it reverses at 256 su/s, faster than it drives forward.

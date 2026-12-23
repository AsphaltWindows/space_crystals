# Q0327 — May a released vehicle's parking spot exclude spots it can only reach by a loop?

- **Date**: 2026-12-23T11:48:00Z
- **Blocking**: no. Proceeding on the assumption that it may (option B).
- **Docs**: `core/entities.md > Object Type` 7 (Default rally point for vehicle buildings, Parking around a taken rally point); `systems/units.md > Ground Collision` (Vehicles: a point inside the turning circle is reached by a forward loop)

## Question
When a newly released vehicle parks at the free spot nearest its rally point where it fits, may spots that it could only reach by a forward loop from the door be left out?

## Context
In a test, a Factory releases five Raptors and five Twisters to its default rally point. Once the point is taken, they park around it.

One Twister's nearest free spot is 90 su out from the door and 64 su to the side. That is inside its 80 su turning circle as it comes out of the door, so it can reach the spot only by a forward loop. A Twister parked earlier, 112 su straight out, stands in the loop's way. The released Twister stalls in the doorway, and the exit stays blocked: the very thing the default rally point is there to prevent.

## Options
- **A. As written**: the nearest free spot where the vehicle fits, even one it can reach only by a loop. A later vehicle can stall in the doorway when an earlier one stands in that loop.
- **B. The nearest free spot that a vehicle which can't turn in place can reach without a loop** (the assumption being built): spots inside its turning circles as it comes out of the door are left out. The area right beside the exit lane stays clear, and vehicles park a little farther out.
- **C. As written, but a vehicle that can't reach its spot takes the next one.** The first vehicle that tries still stalls in the doorway for the stuck time.

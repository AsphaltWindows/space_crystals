# Q0297 — The Tunnel menus doc lost its EjectMenu heading

- **Date**: 2026-12-17T04:40:00Z
- **Blocking**: no. Code keeps citing `factions/syndicate/tunnel_menus.md > EjectMenu` until the heading is back or renamed.
- **Docs**: `factions/syndicate/tunnel_menus.md > Tunnel ObjectInterfaceState` (Rally point; EjectMenu)

## Question
Can the `### EjectMenu:` heading come back above the EjectMenu's text in `tunnel_menus.md`? If the section now has another name, which?

## Context
When the Tunnel's rally point was added (Q0291), the new `### Rally point` section took the place of the `### EjectMenu:` heading. The EjectMenu's text ("Displays a grid of unit type tiles…", the click that ejects, the panel staying in the menu, the greyed tiles, ejected units with no rally point, Z) now runs on under Rally point, with no heading of its own.

48 citations in the code and docs name `factions/syndicate/tunnel_menus.md > EjectMenu`. They now point at no section, and a reader who follows one lands in Rally point.

## Options
- **A. Restore the heading** `### EjectMenu:` above "Displays a grid of unit type tiles…". Implementation: none.
- **B. Name the section something else.** Implementation: the 48 citations renamed.

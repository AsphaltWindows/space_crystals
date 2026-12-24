# Q0341 — When Suppress lands on an illusion that is already mirroring, does the mirror end?

- **Date**: 2026-12-24T21:51:43Z
- **Blocking**: no. Proceeding as built: the mirror ends as a channel does, and the illusion stands without mirroring while its parent goes on channelling.
- **Docs**: `factions/cults/units/prayer_mobile.md > Abilities` (Suppress: a channel ends when it lands; edge case 3, illusions still mirror)

## Question
A Disciple channels Shroud and its illusions mirror it. Suppress then lands on one illusion, not on the Disciple. Does that illusion's mirror end, or does it go on mirroring?

## Context
Edge case 3 says a suppressed illusion still mirrors the Shroud its unsuppressed parent **starts**, and a test now pins that: Suppress lands first, the parent starts Shroud, the illusion mirrors it. The general rule says a **channel** ends when Suppress lands. The code treats a running mirror as a channel: Suppress ends it, and it doesn't come back while the parent's channel goes on, since an illusion takes up its mirror only when its parent's channel starts. The docs don't say which rule wins for a mirror already running.

## Options
- **A. The mirror ends, as a channel** (as built). The suppressed illusion stops mirroring while its parent goes on channelling. A watching enemy sees it stop, as a real Disciple would.
- **B. The mirror goes on.** An illusion's mirror isn't a channel of its own, so Suppress leaves it running, as it would let one start. A watching enemy sees a suppressed figure still channelling, which gives it away as an illusion, as edge case 3 accepts.

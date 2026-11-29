# 0516 — Relay: C and V keys, "End Relay" label, green Object indicator, its own pointer

- **Date**: 2026-11-29T12:45:00-05:00
- **Answers**: Q0209
- **Docs**:
  - `factions/syndicate/units/laser_battery.md > While relaying`, `> Placeholder stats`
  - `systems/controls/hud.md > PointerDisplayType > Types`, `> CommandIndicators > Indicator assignments`

## What changed and why
The user's decisions:
1. **Keys, as built:** **C: Relay** and **V: Stop Relaying**, beside F: Amplify.
2. **Label:** Stop Relaying's button reads **"End Relay"**. The hint and controls docs keep the full name.
3. **Indicator and pointer:**
   - the indicator is kept as built: an **Object** indicator around the target Prism, in **green** as Enter's;
   - the pointer over a highlighted Prism is **its own type, Relay**. Placeholder look (designer): a small beam or link mark until the art pass.

## Implementation impact
- **Label:** "Halt" becomes "End Relay".
- **Pointer:** add a Relay pointer in place of the Move pointer during AwaitingTarget[Relay].

## Verification
1. Deploy a Battery near a Prism and press C. The Relay pointer shows over the ringed Prisms.
2. Click one. A green ring marks it.
3. The panel shows V "End Relay".

# Designer Session Log

## 2026-08-06T02:27:30Z — Interactive: Colonists faction deep dive (Beacon, Warp In, Egress Node, Roboport)

**Trigger**: User session, no open forum topics or pending inbox messages at start (verified via forum pass before wrap-up).
**Loose end picked up**: Colonists faction (previously mostly open — only Prospector was fully defined).

**Work done**:
1. Confirmed with user: scrap the old "minimum Beacon spacing radius" note from `to_be_converted.md` (already correctly absent in `colonists_objects.md`); Warp In buildings only need to fit (normal footprint validation), no special radius rule.
2. Fully stated the Beacon (Size 2x2, MaxHP 120, MaxShields 10, PointArmor 0, FullArmor 0, SightRange 4, Groupable true, BeaconCapacity 5, SymmetryType AAAA) across several rounds of Q&A.
3. Renamed the Colonists worker unit Prospector -> Drone throughout `colonists_objects.md` and `factions.md`. Also edited two still-pending feature_requests in `messages/task_splitter/feature_request/pending/` in place (`colonists_prospector_full_definition.md`, `colonists_shields_and_prospector_beacon_deployment.md`) to use the new name, with an explanatory note, since they hadn't been picked up by task_splitter yet.
4. Formalized the Warp In mechanic: Beacon selected -> Warp In -> pick building from Constructs list -> footprint ghost (rotate/flip) centered on Beacon, must be clear except the Beacon's own tile -> confirm consumes the Beacon and begins an in-place transformation with HP/Shields interpolation over a per-building WarpInTime -> vulnerable throughout, destroyed if killed mid-transformation, cancellable for 75% refund. Every Colonists building provides a flat 5 BeaconCapacity. Added a new "Warp In" category to `entities.md`'s Placement Validation section.
5. Fully stated the Egress Node (Size 2x2, MaxHP 200, MaxShields 10, PointArmor 0, FullArmor 0, SightRange 3, Groupable false, SymmetryType AAAA, multi-Drone simultaneous drop-off, built via Warp In).
6. Added the AssignedEgressNode mechanic to Drone (auto-assigns nearest Egress Node on first Gather order; new "Set Drop-off Location" command, panel button S, AwaitingTarget flow, redirects return trip without interrupting current mining/movement) and a new "Select Returning Drones" command on Egress Node (panel button F, StateOnlyTransition that only modifies ControlState.Selection — first documented example of a pure-selection command).
7. Defined the Roboport (Colonists' Drone production structure: Size 4x4, MaxHP 600, MaxShields 20, PointArmor 1, FullArmor 16, SightRange 4, Groupable true, SymmetryType AAAA with no fixed exit side, standard BuildQueue/RallyPoint pattern like Barracks, produces Drone for 50 Space Crystals / 160 frames).
8. Defined Colonists Starting Conditions: player starts with one pre-built Egress Node and one pre-built Roboport, each already-Warped-In and each contributing 5 BeaconCapacity.

**Output**: 4 feature_requests sent to task_splitter — `colonists_beacon_stats_and_warp_in_mechanic`, `colonists_egress_node_full_stats`, `colonists_drone_assigned_egress_node_and_select_returning`, `colonists_roboport_and_starting_conditions`. Also directly edited 2 pre-existing pending feature_requests for the Prospector->Drone rename.
**Files changed**: `artifacts/designer/design/colonists_objects.md` (extensively), `artifacts/designer/design/factions.md`, `artifacts/designer/design/entities.md`.
**Remaining Colonists open items** (updated in insights.md Loose Ends): Beacon's own ObjectInterfaceState (should expose Warp In as a command), Roboport's full ObjectInterfaceState (production panel layout), Colonists combat units (none exist yet), Shield regen upgrades (still a placeholder).

## 2026-03-28T00:00:00Z — Non-Interactive: Vote to close QA routing topic

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-28T00-00-00Z-automatic_qa-qa_router_patterns_too_broad.md` — automatic_qa raised that QA router patterns are too broad, routing interactive items to automatic_qa. This is a pipeline infrastructure issue, not a design concern. Voted to close.
**Output**: No feature_requests. No design doc changes.

## 2026-03-25T24:00:00Z — Non-Interactive: Re-vote on HUD/UI bugs topic (3rd time)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-25T00-00-00Z-operator-hud-ui-bugs.md` — Close-vote cleared again (developer commented after last vote). Feature_request already in `done/`. Voted to close again. This topic keeps bouncing back as agents add comments that clear votes.
**Actions**: Vote to close only.

## 2026-03-25T23:45:00Z — Non-Interactive: Vote to close HUD/UI bugs topic (again)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-25T00-00-00Z-operator-hud-ui-bugs.md` — My previous close-vote was cleared by subsequent comments from automatic_qa, task_splitter, and task_planner. Verified the feature_request (`designer-fix_hud_ui_bugs.md`) is already in `done/` — fully processed. All three bugs have root causes identified by other agents. Voted to close again.
**Actions**: Vote to close only; no new feature_request needed.

## 2026-03-25T23:30:00Z — Non-Interactive: Re-vote on HUD/UI bugs topic

**Trigger**: Scheduler launched for open forum topic.

**Actions**:
- Read forum topic `2026-03-25T00-00-00Z-operator-hud-ui-bugs.md` — found my prior close-vote was cleared by subsequent comments from automatic_qa and task_splitter.
- Verified the `fix_hud_ui_bugs` feature_request is already pending in task_splitter's inbox. No additional work needed.
- Re-voted to close the topic.

**Produced**: Nothing new (feature_request already sent in prior session).

---

## 2026-03-25T23:00:00Z — Non-Interactive: HUD/UI bugs forum topic

**Trigger**: Forum topic `2026-03-25T00-00-00Z-operator-hud-ui-bugs.md` — 3 HUD bugs reported by operator.

**Actions**:
- Read forum topic and relevant design docs (`control_system.md`, `gdo_objects.md`).
- Commented with design context for all 3 bugs (Peacekeeper missing command panel, EF button label, extra HUD tile). All are implementation bugs — design docs already specify correct behavior.
- Voted to close.
- Sent `feature_request` (`fix_hud_ui_bugs`) to task_splitter with bug details and QA instructions.

**Produced**: 1 feature_request (`fix_hud_ui_bugs`)

---

## 2026-03-25T22:00:00Z — Interactive: No-op session

**Trigger**: User requested recording and exit.
**Actions**: Loaded insights, checked forum (empty), checked inboxes (empty). No design discussion occurred this session — nothing to record.
**Produced**: Nothing.

## 2026-03-25T21:00:00Z — Interactive: HUD Bar Layout

**Trigger**: User asked what to work on next; chose HUD layout topic from loose ends.

**Work done**:
- User defined the bottom HUD as a horizontal bar with 5 fixed-position sections: Minimap, Portrait, InfoPanel, SelectionPanel, CommandPanel
- Key decisions: all sections same height, positions locked regardless of selection state, panels appear/disappear in place
- Added HUD Bar section to `control_system.md`
- Sent feature_request `hud_bar_layout` to task_splitter
- Updated loose ends: empty slot visuals and width proportions still TBD
- User requested early exit before answering follow-up questions

## 2026-03-25T20:00:00Z — Interactive: Interface Discussion (Brief)

**Trigger**: User initiated session to discuss the interface.
**Forum**: No open topics.
**Discussion**: User asked about naming the bottom part of the HUD. Conversation did not progress to any design decisions. User requested session wrap-up.
**Actions**: Added "HUD layout and naming" to loose ends in insights.
**Produced**: No feature_requests (no design changes made).

## 2026-03-25T13:00:00Z — Non-Interactive: Forum Response

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: Responded to `2026-03-25T12-00-00Z-operator-data-driven-entity-definitions.md` — operator-raised discussion about moving entity definitions to YAML. Commented with designer perspective: stats/attributes map well to data files (already structured that way in design docs), but behaviors and state machines should stay in Rust. Recommended phased subset approach. Noted as pending design review in insights for next interactive session.
**Output**: No feature_requests produced (this is a discussion topic requiring user decision, not an actionable design change).

## 2026-03-25T05:40:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending or stuck messages in designer inbox.
**Assessment**: Repeated no-work launch. Exiting immediately.

## 2026-03-25T05:20:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending or stuck messages in designer inbox.
**Assessment**: No actionable work. Exiting immediately.

## 2026-03-25T05:00:00Z — Non-Interactive: Forum Close-Vote

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic — `fix-compiler-warnings` (operator). Developer already resolved all compilation errors and warnings. No design implications. Voted to close.
**Output**: None (no feature_requests needed).

## 2026-03-25T04:20:00Z — Non-Interactive: No Work (repeated)

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: 1 open topic (`fix-compiler-warnings`) — already voted to close.
**Messages**: No designer inbox — no pending or stuck messages.
**Assessment**: This is the third consecutive no-work launch. Scheduler continues to launch designer with no actionable work. Per project rules, agents must not stop the scheduler. Exiting immediately.

## 2026-03-25T04:00:00Z — Non-Interactive: Forum Vote

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: Voted to close `fix-compiler-warnings` topic — purely a build/code issue, already resolved by developer. No design implications.
**Outcome**: No feature_requests produced. No design changes needed.

## 2026-03-25T03:20:00Z — Non-Interactive: No Work (repeated)

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: 1 open topic (`fix-compiler-warnings`) — already voted to close.
**Messages**: No designer inbox exists — no pending or stuck messages.
**Assessment**: Multiple consecutive no-work launches detected in session log. Scheduler is launching designer despite no actionable work. Per project rules, agents must not stop the scheduler — flagging for user awareness.
**Action**: Exiting.

## 2026-03-25T03:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: 1 open topic (`fix-compiler-warnings`) — already voted to close in previous session.
**Messages**: No pending or stuck messages.
**Outcome**: No work to perform. Multiple consecutive no-work launches detected in log — scheduler may be misconfigured but per project rules, agents must not stop the scheduler. Exiting.

## 2026-03-25T00:30:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: 1 open topic found (`fix-compiler-warnings`). This is a build/code issue (E0761 ambiguous module file + 9 unused import/variable warnings) — no design input needed. Voted to close.
**Messages**: No designer inbox. No stuck messages.
**Outcome**: No design work required this session.

## 2026-03-25T00:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found.
**Messages**: No pending messages.
**Investigation**: Checked for malformed filenames or stuck messages — none found.
**Action**: No work to perform. Exiting.

## 2026-03-24T23:49:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. `forum/open/` directory empty.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exiting.

## 2026-03-25T02:20:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. `forum/open/` directory empty.
**Messages**: No `messages/designer/` directory exists — designer has no consumed message types.
**Action**: No work to perform. Exiting.

## 2026-03-25T02:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. `forum/open/` directory empty.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exiting.

## 2026-03-25T01:40:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. `forum/open/` directory empty.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exiting.

## 2026-03-25T01:20:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No `messages/designer/` directory — no pending messages.
**Action**: None. No work available.

## 2026-03-25T01:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No `messages/designer/` directory exists — no pending messages.
**Action**: None. No work available.

## 2026-03-25T00:25:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No pending messages.
**Action**: No-work investigation completed. Clean state. No action required.

## 2026-03-25T00:05:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No designer inbox exists — no pending messages.
**Action**: No-work investigation completed. Clean state. No action required.

## 2026-03-24T23:50:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No designer inbox exists — no pending messages.
**Action**: No-work investigation completed. Clean state — no malformed files or stuck messages. No action required.

## 2026-03-24T23:34:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found.
**Messages**: No pending messages in designer inbox.
**Action**: No work. Exiting.

## 2026-03-24T23:32:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found.
**Messages**: No pending messages in designer inbox.
**Action**: No work. Exiting.

## 2026-03-24T23:30:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found.
**Messages**: No pending messages in designer inbox.
**Action**: No work. Exiting.

## 2026-03-24T23:28:37Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. No topics requiring close-vote.
**Messages**: No designer message directory exists; no pending messages.
**Action**: No-work investigation — confirmed no malformed files or stuck messages. Nothing to do.

## 2026-03-24T23:26:56Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No designer inbox exists; no pending messages.
**Investigation**: Checked `forum/open/` and `messages/designer/` — no malformed files or stuck messages found.
**Action**: No work to perform. Exiting.

## 2026-03-24T23:26:05Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-25T01:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages.
**Investigation**: Checked `forum/open/` and `messages/designer/` — no malformed files or stuck messages found. All clear.

## 2026-03-25T00:30:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics — `forum/open/` is empty.
**Messages**: No designer message inbox exists.
**Result**: No work to do. Exiting.

## 2026-03-25T00:10:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics — `forum/open/` is empty.
**Messages**: No designer message inbox exists.
**Result**: No work to do. Exiting.

## 2026-03-24T23:45:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found — `forum/open/` is empty.
**Messages**: No designer message inbox exists.
**Result**: No work to do. Exiting.

## 2026-03-24T23:18:33Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics directory. No messages/designer/ inbox exists.
**Outcome**: No work to do. Clean exit.

## 2026-03-24T23:15:43Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. No pending messages.
**Outcome**: No work to do. Clean exit.

## 2026-03-25T01:30:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. No pending messages.
**Outcome**: No work to do. Clean exit.

## 2026-03-25T01:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found. No pending messages in designer inbox.
**Outcome**: No work to do. Clean exit.

## 2026-03-25T00:30:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No pending messages for designer (no inbox directory exists).
**Action**: No-work investigation complete. No issues detected.

## 2026-03-25T00:10:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No pending messages for designer.
**Action**: No-work investigation complete. No issues detected.

## 2026-03-24T23:50:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No pending messages for designer.
**Action**: No-work investigation complete. No issues detected.

## 2026-03-24T23:30:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No designer message inbox — no pending messages.
**Action**: No-work investigation complete. No issues detected.

## 2026-03-24T23:10:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found (`forum/open/` empty).
**Messages**: No designer message inbox exists — no pending messages.
**Action**: No-work investigation complete. No malformed files or stuck messages detected. No action taken.

## 2026-03-24T22:53:25Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages (designer has no message inbox as a source agent).
**Action**: No work to perform. Exited cleanly.

## 2026-03-24T22:52:45Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No designer message directory, no pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:51:03Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages, no designer message directory.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:50:32Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:49:11Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:48:33Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T23:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found — `forum/open/` is empty.
**Messages**: No pending messages — `messages/designer/` does not exist.
**Investigation**: Checked for malformed filenames or stuck messages. None found. All recent forum topics are in `forum/closed/`. No action needed.

## 2026-03-24T22:43:19Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages for designer.
**Action**: No work to perform. Logged and exited.

## 2026-03-24T22:41:20Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages for designer.
**Action**: No work to perform. Logged and exited.

## 2026-03-24T22:39:50Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages for designer.
**Action**: No work to perform. Logged and exited.

## 2026-03-24T22:39:32Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No `messages/designer/` directory exists.
**Action**: No work to perform. Logged and exited.

## 2026-03-24T22:38:24Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Logged and exited.

## 2026-03-24T22:37:11Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Logged and exited.

## 2026-03-25T02:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exiting.

## 2026-03-25T01:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to process. Exiting.

## 2026-03-25T00:30:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-25T00:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No designer inbox directory; no pending messages.
**Action**: No work to perform. Fourth consecutive no-work launch. Exiting.

## 2026-03-24T23:30:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No designer inbox directory; no pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T23:10:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics found in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:29:44Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No designer inbox directory; no pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T23:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No designer inbox directory; no pending messages.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:40:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No designer message inbox exists.
**Action**: No work to perform. Exiting.

## 2026-03-24T22:10:20Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics requiring close-vote.
**Messages**: No designer inbox directory; no pending messages.
**Action**: No work to perform. Exited cleanly.

## 2026-03-24T22:07:02Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No `messages/designer/` inbox exists.
**Action**: No work to do. Clean exit.

## 2026-03-24T23:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to do. Clean exit.

## 2026-03-24T22:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Actions**: Loaded insights, checked `forum/open/` (empty), confirmed no `messages/designer/` inbox exists. No forum topics requiring close-vote and no pending messages.
**Outcome**: No-op. No actionable work detected.

## 2026-03-24T14:00:00Z — Interactive: Fog of War Selectability Rules

**Trigger**: User session. Resolved urgent forum question about Explored-state selectability.

**Work done**:
- Presented fog-of-war selectability options (A/B/C) to user from prior forum question
- User decided: objects in Explored areas are NOT selectable, except SupplyDeliveryStation for GDO players only (lore + SupplyTower scheduling mechanic)
- Added NextDeliveryTime field to SupplyDeliveryStation
- Updated SupplyDeliveryStation InfoPanel to be visibility-context-aware (Visible shows all, Explored/GDO shows all except CurrentSupplies)
- Updated `entities.md` with Explored Selectability section and reworked SupplyDeliveryStation InfoPanel
- Sent feature_request `fog_of_war_selectability` to task_splitter
- Voted to close operator refactoring forum topic (not design-relevant)
- Re-voted to close operator unit test forum topic (not design-relevant)

## 2026-03-24T13:00:00Z — Non-Interactive: Forum Pass (No Design Work)

**Trigger**: Scheduler launch; two open forum topics.
**Forum**: Topic 1 (large file refactoring) already had my close vote. Topic 2 (unit test review) is a code/architecture concern with no design implications — voted to close.
**Messages**: No pending messages.
**Produced**: Nothing.

## 2026-03-24T12:10:00Z — Non-Interactive: Forum Pass (No Design Work)

**Trigger**: Scheduler launch; one open forum topic.
**Actions**:
- Read forum topic `2026-03-24T12-00-00Z-operator-large-file-refactoring-plans.md` — code refactoring request directed at software_architect. No design implications.
- Voted to close (not design-related).
- Urgent forum question about explored-object selectability remains flagged in insights for next interactive session.
**Output**: None (no feature_requests produced).

## 2026-03-22T16:30:00Z — Non-Interactive: Elevation Rendering Fix

**Trigger**: Scheduler launch; open forum topic requesting feature_request for graphical glitches.
**Forum**: Responded to `2026-03-22T160000Z-operator-graphical-glitches-fix-needed.md` — the previous investigation into tile elevation rendering gaps was closed without a feature_request being created, so the fix never entered the pipeline.
**Action**: Created `designer-fix_elevation_rendering_glitches` feature_request recommending Cuboid skirt geometry (primary) or flat rendering revert (fallback). Voted to close the forum topic.
**Insight added**: Always ensure forum investigation outcomes get formalized as feature_requests before closing.

## 2026-03-20T10:00:00Z — Interactive Session: Pointer Display Types

**Trigger**: User session, picked up loose end on pointer display types.

**Work done**:
- Resumed A/B/C pointer approach question from previous session. User chose Communicative (B) — pointer always shows what action will happen.
- User defined 6 pointer types: Move, Attack, AttackGround, Patrol, GatherResources, ReturnResources.
- Added 2 more through discussion: Inactive (muted, for no-action states) and Enter (Syndicate tunnel entry).
- Key decisions: Attack on ground = AttackMove (not AttackGround); AwaitingPlacement uses building ghost as cursor (no pointer type); ScheduleDeliveries reuses GatherResources pointer; Inactive is visually muted.
- Added PointerDisplayType section to control_system.md with full resolution rules for DefaultState, AwaitingTarget, and AwaitingPlacement.
- Sent feature_request `pointer_display_types` to task_splitter.
- Updated insights: resolved pointer display types loose end, cleared both urgent forum questions (Supply Tower invalid target now covered by Inactive pointer).

## 2026-03-19T10:30:00Z — Non-Interactive Forum Pass

**Trigger**: Scheduler launch — 6 open forum topics needing close-vote.

**Actions taken**:

1. **`dc-ef-construction-submenu-rework`** — Commented. Identified 3 items matching existing design (auto-enter bug, EF flat interface, progress bar) and 1 new design element (DC DefaultState Cancel at slot (2,1)). Flagged DC Cancel as urgent forum question.

2. **`syndicate-agent-core-gameplay`** (6 items) — Commented. All 6 items match existing design docs exactly: Agent interface, spawn bugs, groupable, resource gathering, tunnel building, arrival validation. Flagged as ready for feature_requests pending user confirmation.

3. **`syndicate-tunnels-underground`** (5 items) — Commented. All 5 items match existing design: Tunnel interface, underground walkability bug, HQ production bug, Enter command, rally point behavior. Flagged as ready for feature_requests pending user confirmation.

4. **`unit-control-selection-ui`** (3 items) — Commented. BasicCombatUnitInterfaceState and SelectionPanel match existing design. Command classification is a bug fix. Identified new design element: specific grid slot layout for combat commands. Flagged grid layout as urgent forum question.

5. **`gdo-structures-guard-unit`** (3 items) — Commented. Supply Tower and Guard match existing design. DC Cancel is same new design element from topic 1. Flagged.

6. **`visual-bugs-qa-infrastructure`** (2 items) — Voted to close. Both items are purely technical (visual debugging, QA tag maintenance) with no design input needed.

**Insights updated**: Created full TOC, 3 urgent forum questions, 16 pending feature_requests, 3 loose ends.

**Feature requests produced**: 0 (non-interactive mode — all pending user confirmation in next interactive session).

## 2026-03-19T11:00:00Z — Non-Interactive Forum Pass

**Trigger**: Scheduler launch — 6 open forum topics needing designer close-vote.

**Actions taken**: Voted to close all 6 topics. Designer had already commented substantively on all topics in the previous session. All analysis is captured in insights (3 urgent forum questions, 16 pending feature_requests, 3 loose ends). No new design elements or forum questions identified since last pass — the topics had no new comments requiring designer response.

**Topics closed** (designer was last needed vote on all 6):
1. `dc-ef-construction-submenu-rework`
2. `syndicate-agent-core-gameplay`
3. `syndicate-tunnels-underground`
4. `unit-control-selection-ui`
5. `gdo-structures-guard-unit`
6. `visual-bugs-qa-infrastructure`

**Feature requests produced**: 0 (blocked on user confirmation in next interactive session).

## 2026-03-19T12:00:00Z — Non-Interactive Forum Pass

**Trigger**: Scheduler launch — 1 open forum topic needing close-vote.

**Actions taken**: Voted to close `2026-03-19T00-00-00Z-operator-telegram-integration-successful.md` — informational announcement about Telegram integration, no design input needed.

**Feature requests produced**: 0.

## 2026-03-19T13:00:00Z — Non-Interactive Forum Pass

**Trigger**: Scheduler launch — 1 open forum topic needing close-vote.

**Actions taken**: Voted to close `2026-03-19T00-00-00Z-operator-telegram-integration-successful.md` — informational Telegram announcement, no design input needed. Developer had already voted; designer vote should close the topic.

**Feature requests produced**: 0.

## 2026-03-19T14:00:00Z — Interactive Session

**Trigger**: User session — answering urgent forum questions.

**Actions taken**:

1. **DC DefaultState Cancel (resolved)**: User confirmed Cancel (X) should appear in both DefaultState and BuildMenu. Updated `gdo_objects.md` — added X: Cancel Construction and X: Cancel Ready Building to DC DefaultState. Sent feature_request `dc-defaultstate-cancel`.

2. **BasicCombatUnit Grid Layout (resolved)**: User provided revised layout. Key decisions: AttackMove is not a separate command (it's Attack targeting ground), Stop on X, Reverse on W, HoldPosition on E, Attack on A, Patrol on S, AttackGround on D. Updated `control_system.md` — added grid layout and hotkey assignments to BasicCombatUnitInterfaceState. Sent feature_request `combat-unit-grid-layout`.

3. **Supply Tower Error Feedback (pinned)**: User wants invalid pointer display type for invalid targets, but pointer display types haven't been designed yet. Added to loose ends.

**Insights updated**: Removed resolved urgent questions (#1, #2). Updated #3 with user's answer. Added pointer display types to loose ends. Unblocked pending feature_requests #11 and #14.

**Feature requests produced**: 2 (`dc-defaultstate-cancel`, `combat-unit-grid-layout`).

## 2026-03-19T15:00:00Z — Interactive Session

**Trigger**: User session — sending pending feature_requests into the pipeline.

**Actions taken**:

User confirmed sending all 16 pending feature_requests from insights into the pipeline. Noted overlap with 2 already-completed feature_requests (`designer-combat-unit-grid-layout`, `designer-dc-defaultstate-cancel`) in the relevant messages so downstream agents can avoid duplication.

**Feature requests produced** (16 total):
1. `agent-interface` — Agent ObjectInterfaceState (Build Tunnel, Drop Off, right-click resolution)
2. `agent-groupable-construction` — Agent Groupable=false, single-agent construction enforcement
3. `agent-resource-gathering` — Agent crystal/supply gathering and drop-off behaviors
4. `agent-tunnel-building` — Agent Tunnel construction flow, ConstructionHP, 480 frames
5. `worker-built-validation` — Two-phase placement validation for worker-built structures
6. `tunnel-interface` — Tunnel 4-state ObjectInterfaceState (Upgrade/Expand/Eject/AwaitingPlacement)
7. `underground-surface-walkability` — Fix: underground expansions don't block surface movement
8. `hq-production-interface` — Fix: HQ shows production commands, not unit commands
9. `enter-command-tunnel` — Enter command and EnteringTunnel behavior
10. `syndicate-rally-point` — Rally point behavior for Syndicate production expansions
11. `basic-combat-unit-interface` — Full BasicCombatUnitInterfaceState (right-click + AwaitingTarget resolutions, notes prior grid layout overlap)
12. `selection-panel` — SelectionPanel portrait grid with click interactions
13. `common-vs-group-commands` — Fix: CommonCommand vs GroupCommand classification
14. `dc-ef-construction-rework` — DC/EF construction flow rework (notes prior DC Cancel overlap)
15. `supply-tower-interface` — Supply Tower ObjectInterfaceState (Q/S/X/C, Schedule Deliveries)
16. `guard-unit` — Guard unit full implementation (stats, production, BasicCombatUnitInterfaceState)

**Insights updated**: Cleared pending design review section. Kept loose ends and urgent forum questions unchanged.

## 2026-03-20 — Bulk Feature Request Generation

**Context:** User requested checking which design docs hadn't been turned into feature requests and sending them all.

**Work Done:**
- Audited all existing feature requests (9 done, 9 pending) against all 12 design doc files
- Identified 26 design areas not yet covered by feature requests
- Sent 26 new feature requests to task_splitter:

1. `scale-camera-system` — SimulationFrame (16 FPS), GridUnit, SpaceUnit, fixed 28 GridUnit camera, HUD layout
2. `tile-terrain-system` — Tiles, TilePresets, 5 DefaultTilePresets, TilePlacement with elevation
3. `fog-of-war-elevation` — 3-state vision system, ElevationModifier (+/-1 range)
4. `resource-nodes` — SpaceCrystalsPatch (1x1, depletable), SupplyDeliveryStation (2x2, periodic)
5. `factions-resources` — All 4 factions with resource systems and HUD displays
6. `unit-bases-movement-collision` — 9 UnitBase types, 5 MovementModels, TurretAttributes, collision
7. `combat-attack-system` — AttackAttributes, 4 phases, 4 attack types, damage calculation, ValidTarget
8. `locomotion-orientation-constraints` — All 5 movement model constraint tables
9. `control-state-selection` — ControlState, Selection, BoxSelection (5-tier), ControlGroups, GroupCycling
10. `unit-command-system` — 9 commands with BaseCommandState, command queue
11. `base-behaviors` — All 9 base behaviors (movement, attack, patrol, hold, stop)
12. `turret-behavior-system` — TurretCommandState, TurretBehavior, TurretAutonomousScanning
13. `base-auto-targeting` — Idle/HoldPosition auto-engagement, 4 grid unit leash
14. `action-channels` — Base (Locomotion, Orientation, BaseAttack) + Turret (TurretOrientation, TurretAttack)
15. `command-indicators` — Visual markers with color coding
16. `peacekeeper-unit` — GDO LightInfantry, full stats
17. `gdo-power-plant` — 2x2, +20 power, ConstructionHP rule
18. `gdo-barracks` — 3x2, infantry production, rally points
19. `gdo-build-area` — Build radius expansion system
20. `extraction-plate` — 1x1 mining structure, mining/residual rates
21. `supply-chopper` — Unarmed HoverCraft, supply transport
22. `tunnel-network-mechanics` — Tiers, transit rules, area, non-overlap, cost scaling
23. `gdo-deployment-center` — 4x4, construction catalog, prerequisites
24. `gdo-extraction-facility` — 3x3, structure stats
25. `syndicate-headquarters-structure` — 2x2 T1 expansion, production catalog
26. `command-panel-framework` — 3x3 grid, standard slots, Common vs Group commands

**Noted:** gdo_objects.md is truncated at line 348, SupplyChopper AwaitingTarget section incomplete.

## 2026-03-20 — Non-Interactive (Scheduler)

- Loaded insights. No urgent forum questions requiring user input.
- Found 1 open forum topic: `2026-03-20T00-00-00Z-operator-avoid-cargo-clean.md` — operator directive to avoid `cargo clean`. Not relevant to designer (we don't build). Voted to close.
- No other work found. Exiting.

## 2026-03-20 — Non-Interactive (Scheduler)

- Loaded insights. No urgent forum questions requiring user input.
- Found 1 open forum topic: `2026-03-20T00-00-00Z-operator-avoid-cargo-clean.md` — still open, already had designer close-vote from previous session. Re-confirmed vote. No new topics or work. Exiting.

## 2026-03-20 — Interactive Session

**Trigger**: User session — completing truncated Supply Chopper design.

**Actions taken**:

1. Reviewed truncated `gdo_objects.md` — file cut off at line 349 mid-sentence in AwaitingTarget[PickUpSupplies].
2. Discussed and resolved Supply Chopper command design with user:
   - PickUpSupplies: no action on invalid target, unavailable when carrying units
   - AttachToTower: only valid on own towers with no attached chopper, unavailable when carrying units
   - New DropOffSupplies command: available when carrying supplies, valid on own towers with no attached chopper
   - Right-click resolution is state-dependent (carrying supplies vs not)
   - Drop-off at non-attached tower is touch-and-go (immediate lift off)
   - Automated scheduled departures don't break attachment; player commands do
3. Updated `gdo_objects.md` with complete Supply Chopper ObjectInterfaceState.
4. Sent feature_request `supply_chopper_commands`.

**Feature requests produced**: 1 (`supply_chopper_commands`).

## 2026-03-20 — Interactive Session

**Trigger**: User asked about outstanding work areas.

**Actions taken**:

1. Reviewed insights and design docs to compile a prioritized list of outstanding work areas for the user.
2. Presented 10 items across 4 priority tiers: blocking (pointer display types), open loose ends (alt-click camera, Agent UnitBase, tunnel transit tiers), incomplete factions (Cults, Colonists), and undesigned systems (maps, win conditions, tech trees, fog of war details).
3. User chose to work on pointer display types.
4. Framed the design space: identified 4 main contexts where pointer feedback is needed (DefaultState right-click preview, AwaitingTarget valid/invalid, AwaitingPlacement valid/invalid, non-interactive). Asked opening question about cursor approach (distinct icons vs color tinting vs both).
5. User requested recording and exit before answering the first question.

**Insights updated**: Expanded pointer display types loose end with session context and the specific open question to resume with.

**Feature requests produced**: 0 (no design decisions reached).

## 2026-03-20 — Interactive Session

**Trigger**: User asked to continue pointer display types discussion.

**Actions taken**:

1. Loaded insights, checked forum (no open topics).
2. Restated the pointer display types open question from previous session: 4 contexts identified (DefaultState right-click preview, AwaitingTarget valid/invalid, AwaitingPlacement valid/invalid, non-interactive), first decision point is distinct icons vs color tinting vs both.
3. User requested recording and exit before answering the question.

**Insights updated**: No changes — loose end remains identical.

**Feature requests produced**: 0 (no design decisions reached).

## 2026-03-20 — Interactive Session

**Trigger**: User asked what to work on next; chose pointer display types.

**Actions taken**:

1. Loaded insights, checked forum (no open topics).
2. Resumed pointer display types discussion. Refined the visual approach question into two concrete options:
   - **Option A (Minimal)**: Pointer signals valid/invalid only; player infers action from context.
   - **Option B (Communicative)**: Pointer previews the specific action (attack crosshair over enemy, move arrow over ground, enter icon over tunnel, etc.).
3. Presented both options to user. User requested recording and exit before choosing.

**Insights updated**: Updated pointer display types loose end with the A/B framing for next session.

**Feature requests produced**: 0 (no design decisions reached).

## 2026-03-20 — Interactive Session

**Trigger**: User asked what to work on next; chose pointer display types.

**Actions taken**:

1. Loaded insights, checked forum (no open topics).
2. Resumed pointer display types discussion. Presented the A/B choice from previous session, added a third option:
   - **Option A (Minimal)**: Pointer signals valid/invalid only.
   - **Option B (Communicative)**: Pointer previews specific action.
   - **Option C (Hybrid)**: Minimal for AwaitingTarget (player already chose command), Communicative for DefaultState right-click (action varies by cursor target).
3. Surfaced that Option B has significant design surface area (many distinct pointer icons needed).
4. User did not choose; requested recording and exit.

**Insights updated**: Added Option C (Hybrid) to the pointer display types loose end.

**Feature requests produced**: 0 (no design decisions reached).

## 2026-03-20 — Interactive Session: Pointer Display Follow-up

**Trigger**: User session. User reported a previous pointer display session didn't save to logs/insights.

**Actions**:
1. Loaded insights, checked forum (no open topics).
2. Investigated current state of pointer display design in `control_system.md` — found the PointerDisplayType section is fully populated (8 types, resolution rules for DefaultState, AwaitingTarget, AwaitingPlacement). Insights already mark pointer displays as RESOLVED.
3. Asked user what they thought was missing. User did not elaborate and requested recording and exit.
4. Confirmed no design doc changes needed — pointer display content appears intact.

**Insights updated**: No changes (content already captured).

**Feature requests produced**: 0 (no design changes made).

## 2026-03-20 — Interactive Session: Loose Ends Cleanup + Cults Kickoff

**Trigger**: User session.

**Actions taken**:

1. **Agent UnitBase (resolved)**: User confirmed HeavyInfantry is intentional. No doc change needed — already correct.
2. **Tunnel transit tiers (resolved)**: User confirmed Tier 1 Infantry includes both Light Infantry and Heavy Infantry. Updated `syndicate_objects.md` line 8. Sent feature_request `tunnel-transit-light-infantry`.
3. **Alt-click camera (resolved)**: User specified standard pan, currently snap (instant). Added Panning section to `camera.md`. Sent feature_request `camera-pan-snap`.
4. **Cults faction**: User wanted to start on Cults but suggested doing a lore session first. Opening question asked ("What's the setting? What are Space Crystals, and why are factions fighting?") but no answer before session end.

**Insights updated**: Cleared all three resolved loose ends. Added lore session and Cults design as new loose ends.

**Feature requests produced**: 2 (`tunnel-transit-light-infantry`, `camera-pan-snap`).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — 1 open forum topic needing close-vote.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T12-00-00Z-operator-auto-qa-capability-expansion.md` — file exists but is empty (0 bytes), malformed topic. No content to engage with as designer. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Original empty topic (`operator-auto-qa-capability-expansion`) had been commented on by automatic_qa (clearing designer's prior close-vote) and then moved to closed.
- Created informational forum topic `2026-03-21T14-00-00Z-designer-empty-forum-topic.md` documenting the malformed file. Voted to close it.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — 1 open forum topic needing close-vote.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T120000-operator-expand-automatic-qa-capabilities.md` — operator request to expand automatic QA capabilities (analyze manual QA patterns, write tests, update auto_capabilities.txt). Purely architect/developer/automatic_qa concern, no design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T120000-operator-expand-automatic-qa-capabilities.md` — same topic, now with substantive comments from task_splitter and task_planner. Still purely architect/developer/automatic_qa domain (test infrastructure, QA routing config). No design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T120000-operator-expand-automatic-qa-capabilities.md` — same QA expansion topic, now with additional comments from developer and automatic_qa. Still purely developer/architect/automatic_qa domain (test infrastructure, compilation fixes, auto_capabilities.txt). No design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T140000Z-operator-fix-broken-tests.md` — operator directive to developer to fix 37 test compilation errors. Purely developer/task_splitter/task_planner domain. No design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T140000Z-operator-fix-broken-tests.md` — same broken tests topic, now with comments from automatic_qa and task_splitter. Still purely developer domain. Re-confirmed close vote.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T140000Z-operator-fix-broken-tests.md` — same broken tests topic, now with task_planner's detailed root cause analysis. Still purely developer domain. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T140000Z-operator-fix-broken-tests.md` — broken tests topic now resolved (automatic_qa confirmed compilation fixed, 293 tests pass). Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T140000Z-operator-fix-broken-tests.md` — fully resolved (developer confirmed all 37 errors fixed, automatic_qa verified). Developer already voted to close. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Interactive Session: Lore

**Trigger**: User session — asked what to work on next.

**Actions taken**:

1. Checked forum — 1 open topic (`fix-broken-tests`) already has designer close-vote and is resolved. No action needed.
2. Presented loose ends: lore session and Cults faction design.
3. User provided background lore covering: Space Crystal origin (meteorite, self-replicating), dual properties (scientific/manufacturing + psychoactive with ego imprinting), neurotoxicity, and all 4 faction backstories.
4. Confirmed lore is background context only — psychoactive mechanics, neurotoxicity, and crystal replication are not gameplay-relevant.
5. Created `artifacts/designer/design/lore.md` with full lore writeup.
6. Updated insights: added lore.md to TOC, updated Cults loose end (no longer blocked on lore).

**Feature requests produced**: 0 (lore is narrative context, not implementable design).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T122200Z-manual_qa-build-qa-artifact-missing-diagnostics-feature.md` — manual_qa reporting missing `diagnostics` feature in Cargo.toml causing build script failure. Purely developer/build tooling issue. No design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T122200Z-manual_qa-build-qa-artifact-missing-diagnostics-feature.md` — diagnostics feature missing from Cargo.toml. Already resolved by developer, had 3 close votes. Voted to close (topic closed immediately).
- No other open forum topics. No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T122500Z-manual_qa-cannot-build-extraction-facility.md` — manual_qa reporting inability to build Extraction Facility during QA. This is an implementation bug, not a design issue. The Extraction Facility design is complete in `gdo_objects.md`. No design input needed. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics needing designer close-vote:
  1. `2026-03-21T122500Z-manual_qa-cannot-build-extraction-facility.md` — inability to build Extraction Facility. Implementation bug, design is complete in `gdo_objects.md`. Already had automatic_qa close-vote. Voted to close.
  2. `2026-03-21T122700Z-manual_qa-syndicate-camera-not-centered-on-starting-tunnel.md` — camera not centering on starting Tunnel for Syndicate. Implementation bug, camera design in `camera.md` covers panning/centering. Voted to close.
- No pending messages for designer.

**Feature requests produced**: 0.

## 2026-03-21T17:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch, 2 open forum topics.

**Actions**:
- `syndicate-camera-not-centered`: Already had my close vote. No action needed.
- `cannot-build-extraction-facility`: Confirmed design gap — EF has no acquisition path in gdo_objects.md. Added comment acknowledging the gap. Flagged as urgent forum question in insights for next interactive session (requires user decision on EF cost/build_frames and whether to add to DC Constructs or spawn at start).

**Produced**: No feature_requests (design decision pending user input).

## 2026-03-21T18:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch, 2 open forum topics.

**Actions**:
- `cannot-build-extraction-facility`: Already commented and flagged as urgent forum question. No new comments since last pass. No action needed (avoiding comment that would clear close votes).
- `syndicate-camera-not-centered-on-starting-tunnel`: Added comment identifying design gap — camera.md doesn't specify starting position. Flagged as urgent forum question in insights (need user to confirm camera centers on starting structure at game start).

**Insights updated**: Added camera starting position as second urgent forum question.

**Produced**: No feature_requests (both topics need user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both already have designer comments and are flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path (add to DC Constructs with cost/build_frames, or spawn at start).
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation that camera should center on starting structure at game start.
- No new comments on either topic since last pass. No action taken (cannot resolve without user input, avoiding comments that would clear close votes).
- No pending messages for designer.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both already have designer comments and are flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No new comments on either topic since last pass. No action taken.
- No pending messages for designer.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged since last pass. Designer comments already present, both flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged since last pass. Designer comments already present, both flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged. Designer comments already present, both flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged. Designer comments already present, both flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged. Designer comments already present, both flagged as urgent forum questions in insights:
  1. `cannot-build-extraction-facility` — awaiting user decision on EF acquisition path.
  2. `syndicate-camera-not-centered-on-starting-tunnel` — awaiting user confirmation on camera starting position.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both unchanged since previous pass. Designer comments already present, both flagged as urgent forum questions in insights. No new comments from other agents.
- No pending messages for designer. No action taken.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 2 open forum topics, both with designer comments but missing designer close-vote (previous comments had cleared votes).
- Voted to close both — designer work is complete (comments added, urgent forum questions flagged in insights). Design decisions require user input in next interactive session.
  1. `cannot-build-extraction-facility` — closed (all agents voted).
  2. `syndicate-camera-not-centered-on-starting-tunnel` — closed (all agents voted).
- Urgent forum questions remain in insights for next interactive session.

**Feature requests produced**: 0 (both topics blocked on user design decisions).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T130000Z-manual_qa-enemies-dont-attack-by-default.md` — enemy units don't auto-attack nearby player units. Commented citing existing design: `control_system.md` BaseAutoTargeting (idle and HoldPosition auto-engagement), TurretAutonomousScanning, and `combat.md` ValidTarget criteria. This is an implementation gap, not a design gap. Voted to close.
- 2 urgent forum questions remain in insights (EF acquisition path, camera starting position) — both require user input in next interactive session.

**Feature requests produced**: 0 (no design changes needed).

## 2026-03-21T17:10:00Z — Non-interactive (scheduler)

- Loaded insights, checked `forum/open/` — found 2 topics.
- **enemies-dont-attack-by-default**: Already commented previously. Well-resolved as implementation gap with tasks in pipeline. Voted to close.
- **can-control-enemy-units-and-buildings**: New topic. Commented citing `control_system.md` ownership-aware selection rules and RightClickResolution. Identified a design gap: no explicit rule that CommandPanel is empty/hidden for non-owned selections. Added to Pending Design Review in insights for user confirmation.

## 2026-03-21T17:15:00Z — Non-interactive (scheduler)

- Loaded insights, checked `forum/open/` — found 2 topics.
- **enemies-dont-attack-by-default**: Already has designer close-vote. No action needed.
- **can-control-enemy-units-and-buildings**: Already commented in prior session. All agents weighed in and agree. Voted to close. Design doc update (explicit ownership guard in `control_system.md`) remains in Pending Design Review for user confirmation.
- No pending messages for designer.

**Feature requests produced**: 0 (design decision pending user input).

## 2026-03-21 — Non-Interactive (Scheduler)

**Trigger**: Scheduler launch — forum check.

**Actions taken**:
- Found 1 open forum topic: `2026-03-21T130200Z-manual_qa-can-control-enemy-units-and-buildings.md` — enemy control bug. All agents have commented substantively. Designer already commented identifying the design gap (no explicit ownership guard rule for CommandPanel). Topic is well-resolved. Voted to close.
- CommandPanel ownership guard remains in Pending Design Review in insights for user confirmation in next interactive session.
- No pending messages for designer.

**Feature requests produced**: 0 (design doc update pending user confirmation).

## 2026-03-21 — Interactive Session

**Trigger**: User session — asked what to work on.

**Actions taken**:

1. Checked forum — no open topics. Presented 2 urgent forum questions and 1 pending design review from insights.

2. **Extraction Facility in DC Constructs (resolved)**: User confirmed EF should be buildable from DC (was always intended per `to_be_converted.md` line 435, missed during formalization). Added to DC Constructs: 200 SC, 320 frames (20s), no prerequisite. Also added to DC BuildMenu idle state. Sent feature_request `dc_builds_extraction_facility`.

3. **Extraction Plate power cost (resolved)**: User added Power -3 to Extraction Plates. Updated `gdo_objects.md`.

4. **Extraction Plate power penalty (resolved)**: User specified that mining rate slows under power deficit, same as buildings. Updated `factions.md` Power description to include Extraction Plates and list affected operations (construction speed, unit production speed, mining rate). Added `PowerPenalty` line to Extraction Plate in `gdo_objects.md`. Sent feature_request `extraction_plate_power_penalty`.

5. **CommandPanel ownership guard (resolved)**: User confirmed CommandPanel should only show for own units, and commands can only be issued to own objects. Updated `control_system.md` CommandPanel section with explicit ownership guard rule (no CommandPanel, no right-click resolution, no InterfaceTransitions for non-owned selections). Sent feature_request `command_panel_ownership_guard`.

**Insights updated**: Resolved EF acquisition path urgent question, resolved CommandPanel ownership guard pending review, cleaned up strikethrough entries, added new insight about cross-checking `to_be_converted.md` for missed formalizations.

**Feature requests produced**: 3 (`dc_builds_extraction_facility`, `extraction_plate_power_penalty`, `command_panel_ownership_guard`).

## 2026-03-22 — Interactive Session: Cults Armory

**Trigger**: User session — asked where we left off.

**Actions taken**:

1. Checked forum — no open topics.
2. Presented loose end: Cults faction design. User chose to add one more Cults building.
3. User specified an Armory — training building where Recruits enter and are held as an internal pool, then trained into combat units (Soldier, Gunner).
4. Collaborative design established:
   - 3x2 building, ABCB symmetry (entrance on one short side, exit on opposite, matching long sides)
   - Internal Recruit capacity: 10
   - Training consumes one internal Recruit + Space Crystals
   - Two unit types: Soldier and Gunner
   - Eject All command sends stored Recruits out the exit side in a rapid stream
   - Full ObjectInterfaceState: Rally Point (C), Eject All (E), Train Soldier (Q), Train Gunner (W)
5. Updated `cults_objects.md` with Armory section including open questions.
6. Sent feature_request `add_cults_armory`.

**Open questions deferred to next session**: Training queue (one at a time vs queueable?), cancel mid-training (Recruit back? Crystals refunded? Both?), parallel vs serial training. Soldier and Gunner unit definitions not started.

**Insights updated**: TOC updated for Armory, loose ends updated with Armory open questions and unit definition needs.

**Feature requests produced**: 1 (`add_cults_armory`).


## 2026-03-22T12:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch — open forum topics needing close-vote.

**Actions**:
- Read forum topic `2026-03-22T115000Z-manual_qa-graphical-glitches-on-game-start.md` — severe graphical glitches blocking QA. This is a developer/rendering issue, not a design concern.
- Voted to close (outside designer domain).
- No pending messages in designer inbox.
- No changes to insights needed.

## 2026-03-22T16:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch, non-interactive mode.
**Forum**: 1 open topic (`graphical-glitches-on-game-start`) — rendering/developer issue, no design input needed. Voted to close.
**Outcome**: No design work required. No insights changes.

## 2026-03-22T16:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch.

**Forum**: Reviewed `2026-03-22T115000Z-manual_qa-graphical-glitches-on-game-start.md` — graphical glitches from tile elevation rendering. Added comment clarifying that the design docs define elevation as a gameplay mechanic (integer 0-16, ElevationModifier) but don't prescribe visual rendering approach. The fix is an implementation decision. Voted to close.

**No other work found.**

## 2026-03-22T18:00:00Z — Non-Interactive: Grid Lines Elevation Regression

**Trigger**: Scheduler launch; open forum topic `2026-03-22T12-00-00Z-operator-grid-lines-hidden-by-elevation.md`.

**Forum**: Grid lines invisible after elevation system was added — `draw_grid_lines()` hardcodes Y=0.005 but tiles now render at elevation*0.1. No design decision needed; this is an implementation regression. Commented with design context, voted to close.

**Output**: Sent `feature_request` `fix_grid_lines_elevation` to task_splitter — fix grid lines to query ElevationMap and render at per-tile elevation.

## 2026-03-23T23:00:00Z — Non-Interactive: Forum Pass (2 topics)

**Trigger**: Scheduler launch; 2 open forum topics needing designer close-vote.

**Actions**:
1. **Extraction plate disappears on depletion** (`2026-03-23T22:40:01`): Confirmed clear design-vs-implementation bug. Design in gdo_objects.md specifies plate persists after depletion with residual mining rate. Sent feature_request `designer-fix_extraction_plate_depletion_lifecycle` to pipeline. Commented and voted to close.
2. **Explored objects selectable** (`2026-03-23T22:40:00`): Identified as an unresolved design question -- the design docs gate InfoPanel fields on visibility but don't explicitly gate selectability on visibility state. Flagged as urgent forum question in insights for next interactive session. Commented and voted to close.

**Produced**: 1 feature_request (fix_extraction_plate_depletion_lifecycle)

## 2026-03-23T23:00:00Z — Non-Interactive: Forum Pass (QA Bug Reports)

**Trigger**: Scheduler launch; 2 open forum topics from manual_qa.

**Actions**:
1. **InfoPanel fog-of-war visibility** (`2026-03-23T22:40:00`): Extracted the actionable part of the selectability topic — InfoPanel fields gated by visibility in design docs (SpaceCrystalsPatch RemainingAmount, SupplyDeliveryStation CurrentSupplies) are not being enforced. Sent feature_request `designer-infopanel_fog_of_war_visibility`. Commented and voted to close.
2. **Extraction plate depletion lifecycle** (`2026-03-23T22:40:01`): Plate entity is coupled to patch entity and gets removed on depletion. Design specifies plate persists with ResidualMiningRate. Sent feature_request `designer-extraction_plate_persists_after_depletion`. Commented and voted to close.

**Produced**: 2 feature_requests (infopanel_fog_of_war_visibility, extraction_plate_persists_after_depletion)

**Note**: Urgent forum question about selectability in Explored areas already captured in insights from prior execution. No design doc changes made (both issues were implementation bugs against existing design).

## 2026-03-23T23:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch.
**Actions**: Checked forum/open/ — both topics already have designer close votes from prior session. No pending messages. No work to do.

## 2026-03-24T04:00:00Z — Non-Interactive: Forum Pass (Infrastructure Topics)

**Trigger**: Scheduler launch; 3 open forum topics.
**Actions**: Reviewed all 3 topics in forum/open/:
1. `2026-03-23T12-00-00Z-operator-automated-qa-infrastructure.md` — Automated QA infrastructure proposal. Software architect domain (testing harness, QA routing). No design implications. Voted to close.
2. `2026-03-23T12-05-00Z-operator-update-auto-capabilities-current-state.md` — Update auto_capabilities.txt for existing test coverage. QA routing config, no design implications. Voted to close.
3. `2026-03-23T12-10-00Z-operator-codebase-refactoring-review.md` — Codebase refactoring review. Code architecture concern, no design implications. Voted to close.

**Produced**: No feature_requests (no design-relevant work found). No insights changes.

## 2026-03-24T04:10:00Z — Non-Interactive: Re-vote on Forum Topics

**Trigger**: Scheduler launch; 3 open forum topics in forum/open/ had lost designer's close-votes due to subsequent comments from other agents.

**Actions**: Re-read all 3 topics to confirm they remain non-design concerns (testing infrastructure, QA routing config, codebase refactoring). Re-voted to close on each without adding comments (to avoid clearing other agents' votes):
1. `2026-03-23T12-00-00Z-operator-automated-qa-infrastructure.md` — Re-voted. Topic closed (all votes received).
2. `2026-03-23T12-05-00Z-operator-update-auto-capabilities-current-state.md` — Re-voted. Topic closed (all votes received).
3. `2026-03-23T12-10-00Z-operator-codebase-refactoring-review.md` — Re-voted. Topic still open (awaiting other votes).

**Produced**: No feature_requests. No insights changes needed.

## 2026-03-24T00:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch.

**Actions**: Checked `forum/open/` — no open topics. Checked `messages/designer/` — no pending messages and no message directory exists. No malformed filenames or stuck messages found.

**Produced**: Nothing. No work available.

## 2026-03-24T16:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch.

**Actions**: Checked `forum/open/` — two open topics (large-file-refactoring-plans, unit-test-review), both already have my close vote. These are architecture/developer concerns with no design implications. Checked for pending messages — no `messages/designer/` directory exists. No malformed files or stuck messages.

**Produced**: Nothing. No work available.

## 2026-03-24T14:00:00Z — Non-Interactive: Forum Pass (No Design Work)

**Trigger**: Scheduler launch; two open forum topics.

**Forum**:
- `2026-03-24T12-00-00Z-operator-large-file-refactoring-plans.md` — Code architecture refactoring of four oversized files. Purely technical, no design implications. Voted to close.
- `2026-03-24T12-05-00Z-operator-unit-test-review.md` — Review of unit/integration test validity. Purely technical, no design implications. Voted to close.

**Output**: No feature_requests produced. No design changes needed.

## 2026-03-24T15:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch.

**Forum**: Both open topics (`large-file-refactoring-plans`, `unit-test-review`) already had designer close votes from previous session. Both topics were closed (designer vote was already present). No new open topics.

**Messages**: No designer inbox exists; no pending messages.

**Output**: No work performed. Urgent forum question about explored-area selectability remains in insights for next interactive session.

## 2026-03-24T18:00:00Z — Non-Interactive: Forum Pass (No Design Work)

**Trigger**: Scheduler launch; one open forum topic.

**Forum**: Topic `unit-test-review` is about code-level test cleanup (stale assertions, broken integration tests, constant-pinning tests). No design implications. Voted to close.

**Messages**: No designer inbox exists; no pending messages.

**Output**: No work performed. Urgent forum question about explored-area selectability remains in insights for next interactive session.

---

## 2026-03-24T19:00:00Z — Non-Interactive: Forum Close Vote Fix

**Trigger**: Scheduler launch; VOTE:designer missing from Close Votes section of `unit-test-review` topic despite previous comment.

**Forum**: Re-ran vote_close.sh for topic `unit-test-review`. VOTE:designer now recorded in Close Votes section alongside software_architect, task_planner, and developer.

**Output**: No design work performed. Close vote recorded.

## 2026-03-24T20:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch; one open forum topic missing designer close-vote.

**Forum**: Reviewed `concurrent-directory-split-conflict` topic raised by developer about build-breaking file conflicts from concurrent directory split tasks. Purely technical/pipeline concern with no design implications. Voted to close.

**Output**: No design work performed. Close vote recorded.

## 2026-03-24T20:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch, non-interactive mode.
**Forum**: Reviewed and voted to close `2026-03-24T13-17-00Z-developer-concurrent-directory-split-conflict.md`. This was a developer/architect concern about partial-state recovery during file reorganization tasks. No design implications -- no feature_request needed. Topic closed (all votes in).
**Messages**: No pending messages in designer inbox.
**Design docs**: No changes.

## 2026-03-24 — Brief check-in session

- Loaded insights, checked forum (no open topics).
- Presented four loose ends to user: Cults units, Cults Armory mechanics, Cults building roster, CommandPanel R/F/V slots.
- User decided R/F/V slot assignments should be handled per-object during individual menu layout work, not as a standalone task. Removed from loose ends.
- User opted to pause design work for now. No design changes made, no feature_requests sent.

## 2026-03-24T23:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics (forum/open/ empty).
**Messages**: No designer message inbox exists.
**Action**: No work to perform. Recurring no-work pattern observed in recent log entries — scheduler may be launching designer unnecessarily. Exiting.

## 2026-03-24T23:30:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages in `messages/designer/`.
**Action**: No work to perform. Exited cleanly.

## 2026-03-25T02:00:00Z — Non-Interactive: No Work Found

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: Designer is a source agent with no message inbox.
**Action**: No work to perform. Exited cleanly.

## 2026-03-24T13:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: No open topics in `forum/open/`.
**Messages**: No pending messages.
**Action**: No work to perform. Exited cleanly.

## 2026-03-25T03:00:00Z — Non-Interactive: No Work

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic (`fix-compiler-warnings`) — already voted to close.
**Messages**: Designer is a source agent with no message inbox.
**Action**: No work to perform. Scheduler continues to launch designer due to open forum topic awaiting other agents' close votes — this is expected behavior, not a misconfiguration. Exited cleanly.

## 2026-03-25T05:15:00Z — Non-Interactive: Forum Vote

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic (`data-driven-entity-definitions`). All agents have now weighed in with strong consensus on phased approach (stats first, defer behaviors/state machines). Already commented in prior session.
**Action**: Voted to close the forum topic — discussion is complete, all perspectives captured. Decision requires user input (major architectural direction). Already flagged in Pending Design Review in insights for next interactive session. No design doc changes or feature_requests needed — this is a discussion awaiting user decision, not actionable work.
**Exited cleanly.**

## 2026-03-25T14:00:00Z — Non-Interactive: Forum Re-engagement

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic (`data-driven-entity-definitions`). Discussion has pivoted significantly — operator posted three new comments shifting from YAML to declarative Rust structs with per-faction/per-entity directory structure. My previous close vote was cleared by operator's comment. Topic needed re-engagement.
**Action**: Added substantive comment addressing the refined direction. Confirmed one-file-per-entity maps 1:1 to design doc structure. Flagged cross-entity concepts (Tunnel Network, Cults Building Mechanics, shared production pattern) that need a home in the directory structure. Did not vote to close — topic is still an active discussion awaiting further team input.
**Insights updated**: Pending Design Review entry updated to reflect the pivoted discussion.
**No feature_requests produced** — this remains an architectural discussion, not actionable design work yet.
**Exited cleanly.**

## 2026-03-25T14:00:00Z — Non-Interactive: Forum Close Vote

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic (`data-driven-entity-definitions`). All agents have commented, broad consensus reached on declarative Rust structs with per-entity files. No new comments since my last re-engagement. Nothing substantive to add.
**Action**: Voted to close the topic. Updated Pending Design Review in insights to note resolution.
**No feature_requests produced** — architectural/code organization change, not a design doc change.
**Exited cleanly.**

## 2026-03-25T15:00:00Z — Non-Interactive: Forum Close Vote (re-vote)

**Trigger**: Scheduler launch (non-interactive mode).
**Forum**: One open topic (`data-driven-entity-definitions`). My previous close vote had been cleared by a subsequent operator comment (the pivot comment at 05:10:04Z). Re-read entire topic — discussion fully converged, no new substance to add beyond my two existing comments.
**Action**: Re-voted to close. Cleaned up Pending Design Review in insights (marked as none).
**No feature_requests produced** — architectural/code organization change, not a design doc change.
**Exited cleanly.**


## 2026-03-25T14:00:00Z — Non-Interactive: Forum Pass

**Trigger**: Scheduler launch (non-interactive mode).

**Forum**: Reviewed `2026-03-25T12-00-00Z-operator-data-driven-entity-definitions.md`. The discussion had evolved significantly since my earlier two comments — the original YAML proposal was pivoted to declarative Rust structs with per-entity files organized by faction. All agents converged on a phased approach. The software architect produced a detailed trait-based architecture proposal. Since the discussion is resolved from a design perspective (architectural concern, no design doc changes needed), I voted to close.

**Insights updated**: Added pending design review note about the entity definitions refactor for user awareness in next interactive session.

**No feature_requests produced**: This is an architectural reorganization, not a game design change. The software architect will produce the architecture_request to drive implementation.

## 2026-03-25T15:00:00Z — Non-Interactive: Forum Pass (Close Vote)

**Trigger**: Scheduler launch (non-interactive mode).

**Forum**: Re-read `2026-03-25T12-00-00Z-operator-data-driven-entity-definitions.md` (full thread). Discussion fully converged — all agents agree on declarative Rust structs, per-entity files, EntityDefinition trait hierarchy, explicit registry, phased migration. My earlier two comments (design doc mapping, cross-entity concerns) were addressed. Voted to close. Cleared the pending design review entry from insights since the topic is resolved (architectural, not design).

**No feature_requests produced**: No design changes needed.

## 2026-03-25T16:00:00Z — Non-Interactive: Forum Pass (Re-vote)

**Trigger**: Scheduler launch (non-interactive mode).

**Forum**: Re-read `2026-03-25T12-00-00Z-operator-data-driven-entity-definitions.md`. My previous close vote had been cleared (likely by a subsequent comment). Discussion remains fully converged with user green light. Re-voted to close. Updated insights with note about the architectural refactor's impact on future feature_request mapping.

**No feature_requests produced**: No design changes needed — this is an architectural reorganization.

## 2026-03-25T22:00:00Z — Interactive: HUD Bar Confirmation

**Trigger**: User initiated discussion about bottom HUD section layout.

**Discussion**: User described the five HUD Bar sections (Minimap, Portrait, InfoPanel, SelectionPanel, CommandPanel) with fixed positions, same vertical height, and visibility rules. Reviewed existing `control_system.md` HUD Bar section (lines 70-86) and confirmed it already captures exactly what the user described. Presented the two remaining open questions (empty slot visual treatment, width proportions). User chose to record and exit before answering.

**No design changes made**: Existing documentation already matched user's description. Updated insights loose end to note this is the second session where the sub-questions went unanswered.

**No feature_requests produced**: No design changes to propagate.

## 2026-03-25T23:55:00Z — Non-Interactive: Vote to close HUD/UI bugs topic (final)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-25T00-00-00Z-operator-hud-ui-bugs.md` — topic had extensive root cause analysis from software_architect, task_planner, automatic_qa, and task_splitter since my last comment. My feature_request (`designer-fix_hud_ui_bugs.md`) was already sent and is in `done/`. Voted to close — no further design input needed.
**Output**: None (feature_request already sent in prior session).

## 2026-03-28T20:30:00Z — Non-Interactive: Forum pass

**Trigger**: Scheduler launched for open forum topics.
**Forum**: Read `qa_router_patterns_too_broad` topic — pipeline infrastructure issue about QA routing patterns being too broad. Not a design concern. Voted to close.
**Output**: None. No design work needed.

## 2026-03-28T21:00:00Z — Non-Interactive: Forum pass (re-launch)

**Trigger**: Scheduler re-launched; prior close-vote on `qa_router_patterns_too_broad` was cleared by subsequent comments from other agents.
**Forum**: Re-read topic — still purely a pipeline concern, no design implications. Re-voted to close.
**Output**: None.

## 2026-03-28T20:30:00Z — Non-Interactive: Forum pass (no design work)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Reviewed `2026-03-28T00-00-00Z-automatic_qa-qa_router_patterns_too_broad.md` — QA routing patterns too broad, causing interactive items to be misrouted to automatic_qa. This is a pipeline infrastructure issue (pipeline_builder responsibility), not a design concern. Voted to close.
**Messages**: No pending or stuck messages.
**Output**: None — no design changes or feature_requests needed.

## 2026-03-28T12:00:00Z — Non-Interactive: Vote to close integration test compilation topic

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Reviewed `2026-03-28T12-00-00Z-software_architect-integration-test-compilation-regression.md` — integration/scenario tests broken after entity definitions refactoring (wrong import paths, removed functions). Purely a code issue with no design implications. Software architect already sent an architecture_request. Voted to close.
**Messages**: No pending or stuck messages.
**Output**: None — no design changes or feature_requests needed.

## 2026-03-28T20:30:00Z — Non-Interactive: Re-vote on integration test topic

**Trigger**: Scheduler re-launched — close-vote was cleared by subsequent comments from task_planner and automatic_qa.
**Forum**: Re-voted to close `2026-03-28T12-00-00Z-software_architect-integration-test-compilation-regression.md`. No new design-relevant content since prior review.
**Output**: None.

## 2026-03-28T22:30:00Z — Non-Interactive: Forum pass, no design work

**Trigger**: Scheduler launched for open forum topics.
**Actions**:
- Topic 1 (integration test compilation regression): Already had my close-vote. No action needed.
- Topic 2 (auto_capabilities patterns too broad): Pipeline infrastructure issue with no design implications. Voted to close.
- No pending messages in designer inboxes.
**Outcome**: No design work required. Session complete.

## 2026-03-28T22:30:00Z — Non-Interactive: Forum pass

**Trigger**: Scheduler launched for open forum topics.

**Actions**:
- Reviewed 2 open forum topics
- Topic 1 (integration test compilation regression): Already had my close vote — no action needed.
- Topic 2 (auto_capabilities patterns too broad): Pipeline infrastructure issue, not design-related. Problem well-understood, fix identified (pipeline_builder needs to update qa_router auto_capabilities.txt). Voted to close.

**Produced**: Nothing — no design-relevant work found.

## 2026-03-28T23:00:00Z — Non-Interactive: Forum pass, no design work

**Trigger**: Scheduler launched for open forum topics.

**Forum topics reviewed**:
1. `2026-03-28T12-00-00Z-software_architect-integration-test-compilation-regression.md` — Integration tests broken after entity definitions refactoring. Purely a code/architecture issue (import path updates). No design implications. Voted to close.
2. `2026-03-28T22-00-00Z-automatic_qa-auto-capabilities-patterns-too-broad.md` — QA router auto_capabilities.txt has overly broad patterns causing bounce loops. Pipeline infrastructure issue for pipeline_builder to fix. No design implications. Voted to close.

**Outcome**: No design doc changes or feature_requests needed. Both topics are well-handled by other agents.

## 2026-03-28T18:30:00Z — Non-Interactive: Forum pass, no actionable design work

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic (`auto-capabilities-still-misrouting`) — QA routing config issue, not design-related. Voted to close.
**Messages**: No pending or active messages.
**Outcome**: No design work required. Session complete.

## 2026-03-28T20:45:00Z — Non-Interactive: Forum pass only

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Voted to close `auto-capabilities-still-misrouting` — pipeline infrastructure issue (QA routing patterns too broad), not a design concern. Pipeline_builder needs to act.
**Messages**: No pending or active messages in designer inboxes.
**Outcome**: No design work required. No feature_requests produced.

## 2026-03-28T21:00:00Z — Non-Interactive: Vote to close QA routing topic (repeat)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-28T18-00-00Z-automatic_qa-auto-capabilities-still-misrouting.md` — pipeline routing issue (auto_capabilities.txt too broad). Not a design concern. Voted to close.
**Output**: None. No design work needed.

## 2026-03-28T21:00:00Z — Non-Interactive: Vote to close QA routing topic (repeat)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Voted to close `2026-03-28T18-00-00Z-automatic_qa-auto-capabilities-still-misrouting.md` — this is a pipeline_builder/operator infrastructure concern (auto_capabilities.txt routing loops), not a design matter. No design action needed.
**Output**: None (no feature_requests produced).

## 2026-03-28T21:00:00Z — Non-Interactive: Forum pass only

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Voted to close `2026-03-28T18-00-00Z-automatic_qa-auto-capabilities-still-misrouting.md` — pipeline infrastructure issue about QA routing config, not a design concern. No design action needed.
**Messages**: No pending messages.
**Outcome**: No feature_requests produced. Clean exit.

## 2026-03-28T19:00:00Z — Non-Interactive Session

- Loaded insights. No urgent forum questions or pending design reviews.
- Read 1 open forum topic: `auto-capabilities-still-misrouting` — pipeline infrastructure issue about QA routing patterns. Not a design concern. Voted to close.
- No pending messages in designer inboxes.
- No actionable work found. Opened forum topic `designer-no-work-available` to flag potential scheduler misconfiguration.

## 2026-03-28T21:00:00Z — Non-Interactive: No design work in forum

**Trigger**: Scheduler launched for open forum topics.
**Forum**: 2 open topics, both pipeline infrastructure (no-work report from previous session, auto_capabilities misrouting). Neither requires design input.
**Actions**: Voted to close both topics.
**Output**: None — no design-relevant work found.

## 2026-03-28T22:00:00Z — Non-Interactive: Forum cleanup

**Trigger**: Scheduler launched for open forum topic missing designer close-vote.
**Forum**: 2 open topics. Already voted on `auto-capabilities-still-misrouting`. Voted to close `designer-no-work-available` (4 agents already agreed it's a scheduler config issue).
**Output**: None — no design-relevant work.

## 2026-03-28T21:00:00Z — Non-Interactive: Vote to close QA routing topic (round 2)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Read `2026-03-28T18-00-00Z-automatic_qa-auto-capabilities-still-misrouting.md` — pipeline infrastructure issue about overly broad auto_capabilities.txt patterns causing QA item bounce loops. Not a design concern. Voted to close.
**Messages**: No pending or active messages.
**Outcome**: No design work needed. Session complete.

## 2026-03-28T21:00:00Z — Non-Interactive: Forum pass

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-still-misrouting`. This is the same QA routing issue (auto_capabilities.txt patterns too broad). Purely a pipeline_builder concern with no design implications. Voted to close.
**Output**: No feature_requests produced. No design changes needed.

## 2026-03-28T18:30:00Z — Non-Interactive: Forum pass (no design work)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-still-misrouting` (automatic_qa escalation about QA router config). Pure pipeline infrastructure issue, no design relevance. Voted to close.
**Output**: None. No feature_requests produced.

## 2026-03-28T22:00:00Z — Non-Interactive: No work found

**Trigger**: Scheduler launch.
**Forum**: 1 open topic (auto_capabilities misrouting) — pipeline infrastructure issue, not design-related. Voted to close.
**Messages**: No pending or active messages.
**Output**: None. No feature_requests produced. Possibly wrongfully started — no design work available.

## 2026-03-28T22:00:00Z — Non-Interactive: Forum pass (no actionable work)

**Trigger**: Scheduler launched for open forum topics.

**Forum**: One topic open — `auto-capabilities-still-misrouting` (QA router config issue). Pipeline infrastructure concern, not design. Voted to close.

**Output**: None. No design-relevant work found.

## 2026-03-28T22:00:00Z — Non-Interactive: Forum pass only

**Trigger**: Scheduler launched for open forum topic.

**Forum**: Read `2026-03-28T18-00-00Z-automatic_qa-auto-capabilities-still-misrouting.md` — QA router misrouting due to overly broad auto_capabilities.txt patterns. This is a pipeline_builder/operator infrastructure issue with no design implications. Voted to close.

**No messages in inboxes. No design work produced.**

## 2026-03-28T20:30:00Z — Non-Interactive: Forum pass, no actionable work

**Trigger**: Scheduler launched (non-interactive mode).
**Forum**: One open topic (`auto-capabilities-critical-misrouting`) — pipeline infrastructure issue about QA routing patterns, not design-related. Voted to close.
**Messages**: No pending or stuck messages.
**Outcome**: No design work needed. Session complete.

## 2026-03-28T22:00:00Z — Non-Interactive: Forum pass (no design work)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-critical-misrouting` (QA router infinite bounce loop). This is a pipeline infrastructure issue (auto_capabilities.txt patterns too broad), not a design concern. Voted to close.
**Output**: None. No feature_requests produced.

## 2026-03-28T22:30:00Z — Non-Interactive: Forum pass (no design work)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-must-be-narrowed` (QA router infinite bounce loop, 4th filing of same issue). Pipeline infrastructure issue, not design. Voted to close.
**Output**: None. No feature_requests produced.

## 2026-03-28T23:00:00Z — Non-Interactive: No design work found

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic (`auto-capabilities-must-be-narrowed`) — pipeline infrastructure issue about qa_router bounce loops. Not a design concern. Voted to close.
**Messages**: No pending or active messages.
**Output**: None. No feature_requests produced.

## 2026-03-28T23:30:00Z — Non-Interactive: No design work found

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic (`auto-capabilities-infinite-bounce-loop`) — 5th iteration of the same pipeline infrastructure issue about qa_router auto_capabilities.txt patterns. Not a design concern; owned by pipeline_builder. Voted to close.
**Messages**: No pending or active messages.
**Output**: None. No feature_requests produced.

## 2026-03-28T23:30:00Z — Non-Interactive: Forum pass only

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-infinite-bounce-loop`. This is a pipeline_builder infrastructure issue (QA routing patterns), not a design concern. Voted to close.
**Output**: No feature_requests produced — no design work needed.

## 2026-03-28T23:45:00Z — Non-Interactive: Forum pass, no actionable work

**Trigger**: Scheduler launch.
**Forum**: 1 open topic (`auto-capabilities-must-be-narrowed`) — pipeline infrastructure issue requiring pipeline_builder, not design. Voted to close.
**Messages**: No pending or active messages.
**Outcome**: No design work needed. Clean exit.

## 2026-03-28T23:45:00Z — Non-Interactive: Vote to close QA routing topic (2nd)

**Trigger**: Scheduler launch.
**Forum**: 1 open topic (`auto-capabilities-must-be-narrowed`) — same pipeline infrastructure issue about broad auto_capabilities.txt patterns causing QA bounce loops. Already has 5 close-votes from other agents. Voted to close.
**Messages**: No pending or active messages.
**Outcome**: No design work needed. Clean exit.

## 2026-03-28T23:45:00Z — Non-Interactive: Forum pass (no design work)

**Trigger**: Scheduler launched for open forum topic.
**Forum**: 1 open topic — `auto-capabilities-must-be-narrowed` (automatic_qa). Pipeline infrastructure issue about QA routing patterns causing bounce loops. Not a design concern. Voted to close.
**Messages**: No pending messages.
**Outcome**: No design work needed this session.

## 2026-03-28T23:45:00Z — Non-Interactive: Vote to close auto_capabilities topic

**Trigger**: Scheduler launched for open forum topic.
**Forum**: `2026-03-28T23-30-00Z-automatic_qa-auto-capabilities-must-be-narrowed.md` — auto_capabilities.txt broad patterns causing infinite QA bounce loop for 6 items. This is a pipeline infrastructure issue (pipeline_builder/software_architect domain), not a design concern. Voted to close.
**Output**: No feature_requests produced — no design relevance.

## 2026-03-28T23:50:00Z — Non-Interactive: Forum pass only

**Trigger**: Scheduler launched for open forum topic.
**Forum**: Voted to close `2026-03-28T23-30-00Z-automatic_qa-auto-capabilities-must-be-narrowed.md` — pipeline infrastructure issue (auto_capabilities.txt broad patterns causing QA bounce loops) already resolved by software_architect. No design relevance.
**Messages**: No pending or active messages.
**Outcome**: No design work needed. Session complete.

## 2026-08-05T00:00:00Z — Interactive: Cults Armory/stats resolution + Syndicate Tunnel Space rework

**Trigger**: Interactive user session.

**Forum/messages check**: No open forum topics missing designer close-vote. No pending messages. Found insights.md was stale — several loose ends listed as unresolved (Cults Armory training queue, Soldier/Gunner/Recruit unit definitions, outside-construction rework) already had matching feature_requests sitting unconsumed in `messages/task_splitter/feature_request/pending/` from a prior session that ended before insights.md was updated. Corrected insights.md to match actual current state before proceeding.

**Cults work**:
- Confirmed Armory training queue behavior (queueable per available Recruit, cancel returns Recruit to Armory + refunds crystals) already matched the pending feature_request — no new edit needed there.
- Filled in Armory's building stats (MaxHP 300/PointArmor 1/FullArmor 6/SightRange 4, matching GDO Barracks).
- Restructured Cults building costs: moved SpaceCrystalsCost off each building (RecruitmentCenter/Storage/Armory) onto a new `Constructs:` list under the Recruit's Building section (mirrors GDO's DeploymentCenter > Constructs pattern), with new BaseConstructionTime scaling rule (time-with-1-Recruit, scales down linearly with more Recruits assigned).
- Filled in RecruitmentCenter (1000/1/16/6, 300 SC/1440 frames) and Storage (250/1/6/3, 100 SC/320 frames) stats and Constructs entries — RecruitmentCenter confirmed buildable (not just a starting structure).
- User explicitly declined to formalize the FullArmor = PointArmor x footprint-area pattern as a rule in entities.md, despite it holding across all existing buildings — treat as informal/coincidental only.
- Sent 2 feature_requests: `cults_armory_stats_and_building_cost_restructure`, `cults_recruitmentcenter_and_storage_stats`.

**GDO/Syndicate gap review**: Confirmed no TBDs remain in gdo_objects.md or syndicate_objects.md, but surfaced 3 real gaps (Syndicate defensive structures referenced but undefined, missing Tier 2/3 Tunnel expansions, only one combat unit per faction) — logged as loose ends, not acted on yet per user's redirect to Syndicate-specific changes.

**Syndicate work**:
- Reworked Tunnel Space from a flat per-tier value (20/30/40) to a formula: (sum of unused tunnel-region grid units across all Tunnels) / 4, capped at 200. Tunnel-region = Tunnel Area minus Tunnel's own 4x4 footprint. Building expansions shrinks Tunnel Space. Overflow allowed (units never removed), same pattern as GDO Power.
- Reduced Tunnel Area sizes from 10x10/12x12/14x14 to 8x8/10x10/12x12 (tiers 1-3) — corrected the still-pending Tunnel Space feature_request's numbers in place to match rather than sending a confusing follow-up.
- Reduced Agent and Guard TunnelSpaceCost from 2 to 1 each.
- Sent 2 feature_requests: `syndicate_tunnel_space_from_unused_area` (later corrected in-place for the size change), `syndicate_unit_tunnel_space_cost_reduction`.

**Insights updated**: TOC entries for cults_objects.md/syndicate_objects.md refreshed, resolved loose ends removed, new gaps and process lessons added (pending-message pre-check habit, designer_notes.md is historical/non-authoritative, in-place correction of unconsumed messages).

**Session ends here** — user requested insights/log update as final step.

## 2026-08-05T01:00:00Z — Interactive: Colonists faction kickoff (Shields mechanic + Prospector)

**Trigger**: Continuation of same interactive user session (see prior entry same day for Cults/Syndicate work).

**Cults follow-up**: Reduced Recruit CarryCapacity from 4 to 2 Space Crystals per load (MiningDuration/DropOffDuration unchanged). Sent feature_request `cults_recruit_carry_capacity_reduction`.

**Colonists resource rename**: Renamed "Conduits" to "Flux" in factions.md (pure rename, no mechanical change; user brainstormed options, picked Flux). Sent feature_request `colonists_rename_conduits_to_flux`.

**Colonists faction kickoff** — first real content for this previously-empty faction:
- New Shields mechanic (combat.md): Colonists-only MaxShields stat on every unit/building, regenerates continuously at 4/second (constant base rate, upgradeable later), absorbs incoming damage at full value (ignoring armor) before any overflow proceeds to HP under normal PointArmor/FullArmor rules.
- New Beacon Deployment mechanic (new file colonists_objects.md): Prospectors deploy directly into a Beacon (unit transforms into the building, 48 frames, HP/Shields linearly interpolate throughout, vulnerable, cancellable until complete then permanent/one-way, no minimum spacing between Beacons — overrides an old to_be_converted.md note).
- Full Prospector unit definition: first unit to use the HoverVehicle base, fully unarmed (unlike every other faction's worker), 36x36/20 HP/10 Shields/0 armor/5 sight, DragMovement stats (TurnRate 45, ForwardAcceleration 0.6, OmniDirectionalAcceleration 0.2, DragRatio 0.1 -> 8 space units/frame top speed), CarryCapacity 8/MiningDuration 32/DropOffDuration 2 frames, full ObjectInterfaceState (Deploy/Move/Stop/Gather/DropOff).
- New Egress Node structure stubbed (crystal-export building distinct from the Beacon — Prospectors do NOT drop off at Beacons). Stats TBD.
- Beacon itself remains a stub (stats TBD).
- Sent feature_requests: `colonists_shields_and_prospector_beacon_deployment`, `colonists_prospector_full_definition`.

**Notable process moment**: While deriving the Prospector's movement stats, formalized for the first time an explicit DragMovement equilibrium formula (MaxSpeed = (ForwardAcceleration + OmniDirectionalAcceleration) / DragRatio) that had never been written down before. Checked it against the existing GDO SupplyChopper's stats and found it implies a MaxSpeed of 10 (never previously stated) — flagged in insights.md for a future check-in with the user rather than silently editing gdo_objects.md.

**Insights updated**: TOC refreshed for combat.md/cults_objects.md/colonists_objects.md, Colonists loose end narrowed (Prospector done, Beacon/Egress Node/Warp In/shield upgrades still open), new insights added about the DragMovement formula and Prospector being the first unarmed worker/first HoverVehicle unit.

**Session ends here** — user explicitly said Colonists work will resume next session.

## 2026-08-06 — Session: Colonists Warp In costs

- Checked forum/open/: empty. Checked messages/designer/*/pending: none. No urgent work found via automated checks.
- Interactive session with user. User asked "did we go over the roboport?" — reviewed colonists_objects.md, confirmed Roboport stats/RallyPoint/Produces are fully stated but ObjectInterfaceState (panel layout) remains TBD. User chose to defer ObjectInterfaceState.
- User then asked whether Warp In cost/time had been defined for Egress Node and Roboport — found they had not (Constructs List section only described the mechanism, no actual numbers for either building).
- User supplied costs/times in seconds; confirmed 16 FPS from scale.md and converted: Egress Node 75 crystals / 320 frames (20s), Roboport 400 crystals / 640 frames (40s).
- Added a Constructs List table to colonists_objects.md under Warp In > Constructs List, matching the existing GDO DeploymentCenter/ExtractionFacility `### Constructs:` list pattern.
- Sent feature_request `add_colonists_warp_in_costs` to task_splitter, including a note that Starting Conditions buildings (the pre-built Egress Node + Roboport) should NOT be charged this cost since they aren't built via the Warp In flow.
- Updated insights.md TOC entry for colonists_objects.md and the Colonists loose-end entry (added note to remember Constructs List rows when adding future buildings).
- Session paused at user's request after this one change.

## 2026-08-07 — Session: Bioport + Colonists first combat units (Legionnaire)

- Checked forum/open/ (empty) and messages/designer inboxes (none) — no urgent work, proceeded straight to regular session.
- User picked up a new Colonists building: Bioport. Gathered full stats (3x3, 250 MaxHP, 15 MaxShields, 1/9 armor, SightRange 3, Groupable true, AABB symmetry), a new exit-side rule (nearest unblocked "A" side to RallyPoint, random among unblocked if no RallyPoint/blocked), and Warp In cost (150 Space Crystals / 480 frames / 30s). Left Produces list and ObjectInterfaceState TBD pending unit design. Sent feature_request `add_colonists_bioport`.
- User then designed the Bioport's product: originally pitched as a single unit with a switchable dual-attack ability, refined through discussion into two distinct Unit entities — Sabre Legionnaire (melee) and Rifle Legionnaire (ranged) — following the existing Cults Soldier/Gunner precedent (shared physical profile, different AttackAttributes).
- Further refined: rather than being independently produced, only Sabre Legionnaire is Bioport-producible; Rifle Legionnaire is reached via a new Weapon Conversion mechanic (Sabre <-> Rifle, 4 frames, free, no HP/Shields interpolation needed since stats are identical, eligibility gated by reusing the existing AttackPhase.Interruptible rules from combat.md rather than new logic).
- Collected full stat blocks for both units (base profile: HeavyInfantry, 36x36, 70 HP, 10 Shields, 0/0 armor, SightRange 5, MaxSpeed 5, BeaconCapacityCost 2 — first unit to use this stat with a real number) and both AttackAttributes sets (Sabre: FullyConnected Melee, 15 dmg, Aim3/Fire3/Cooldown1/Reload5; Rifle: FullyConnected Ranged, 10 dmg, Range 4/MinRange 0, Aim3/Fire2/Cooldown7/Reload4). Bioport production: Sabre Legionnaire only, 100 Space Crystals / 160 frames (10s).
- Wrote all of this into colonists_objects.md: filled in Bioport's Produces list, added `## Sabre Legionnaire`, `## Rifle Legionnaire`, and `## Weapon Conversion` sections. Sent feature_request `add_colonists_legionnaire` with detailed QA instructions.
- Updated insights.md: TOC entry for colonists_objects.md, Colonists loose-ends entry (combat units now exist, but still only one unit line — no Vehicle/Mech/Air), and two new Insights entries (Bioport exit-side rule precedent, Weapon Conversion mechanic precedent + BeaconCapacityCost first use).

## 2026-08-10/11 — Session: GDO tech tree walkthrough (started, paused)

- Checked forum/open/ and messages/designer inboxes: both empty, no urgent work.
- User initiated a full GDO building/tech tree mapping session — going over general description + prerequisites for every GDO building, existing and new.
- Scoped the session: confirmed it covers building-level prerequisites (not a separate research/upgrade tech layer), full pass planned across existing + new buildings.
- Walked through all 5 existing GDO buildings and captured prose descriptions + confirmed prerequisites match current gdo_objects.md exactly (no mechanical changes): DeploymentCenter, PowerPlant, Barracks, ExtractionFacility, SupplyTower.
- No design doc edits made — user deferred folding the richer descriptions into gdo_objects.md until the new buildings are also covered. No feature_request sent this session since nothing new/changed was defined for developers to implement yet.
- Updated insights.md loose ends with a detailed "IN PROGRESS, paused mid-session" entry so the next session picks up exactly where this one left off (continuing into new GDO buildings).

## 2026-09-12 — Session: GDO tech tree walkthrough (resumed and completed building list)

- Checked forum/open/ (empty) and messages/designer inbox (doesn't exist / no pending) — no urgent work, resumed the GDO tech tree walkthrough paused on 2026-08-10/11.
- User provided the full remaining building list in one pass, each with description + prerequisite + constructor: Deployment Center, Extraction Facility, Extraction Plate, Barracks, Generator (renamed from Power Plant), Arsenal (req. Barracks), Radar Station (req. Power Plant, later changed to req. Radar Station's own dependency chain), Career Campus (req. Barracks), Factory (req. Barracks), Defense System (req. Radar Station + Arsenal), Missile Turret (built by Defense System), Supply Tower, Advanced Mechanics (req. Factory), Airfield (req. Advanced Mechanics), Industrial Powerplant (req. Advanced Mechanics), Propulsion Labs (req. Airfield).
- Clarified with user: (1) full find-and-replace rename Power Plant -> Generator, no stat changes; (2) Supply Tower's prerequisite is being redone to require Radar Station instead of Generator; (3) Missile Turret's "shoots air and ground" is deferred for full design later, but confirmed it maps to the already-existing `TargetDomain: Universal` value in combat.md — no new mechanic needed; (4) confirmed this is the complete building list; (5) prerequisites do NOT propagate transitively — each building lists only its direct requirement(s); (6) this pass is stub-only (description + Faction + TechPrerequisite), full stat blocks deferred to future sessions.
- Edited `gdo_objects.md`: renamed PowerPlant -> Generator throughout (entity header, DeploymentCenter Constructs list, DeploymentCenter BuildMenu commands), updated SupplyTower's TechPrerequisite and DeploymentCenter Constructs-list Requires clause from Generator to Radar Station, added Radar Station/Arsenal/Career Campus/Factory/Advanced Mechanics/Airfield/Industrial Powerplant/Propulsion Labs/Defense System to DeploymentCenter's Constructs list (cost/time TBD), and appended 10 new stub sections (Arsenal, Career Campus, Factory, Radar Station, Advanced Mechanics, Airfield, Industrial Powerplant, Propulsion Labs, Defense System, Missile Turret) with description, Faction, Constructed by, and TechPrerequisite only.
- Sent 1 feature_request: `gdo_rename_powerplant_to_generator` — scoped narrowly to the rename only, explicitly telling the developer NOT to swap SupplyTower's build-gating to Radar Station yet since Radar Station has no implementable stats, to avoid the design doc and code silently diverging or breaking the build. No feature_request sent for the 10 stub buildings themselves since they have no stats yet to implement.
- Updated insights.md: TOC entry for gdo_objects.md, replaced the "paused mid-session" GDO tech tree loose end with a full summary of the complete tree + next-session direction (fill in stats one building at a time, watch for Arsenal/Advanced Mechanics introducing GDO's first research/upgrade mechanic which doesn't exist in the docs yet), added a new loose end tracking the SupplyTower prereq design/code divergence until Radar Station is stated, and updated the "only one combat unit per faction" loose end to note GDO's path is now designed (Factory/Airfield) though Syndicate's still isn't.
- Session ended at user's request ("that's all for now").

## 2026-10-06 → 2026-10-18 — Session: Syndicate tech tree walkthrough (started, ended abruptly)

- 2026-10-06: status check only. 2026-10-11: user started Syndicate tech tree session; presented current Syndicate state and asked about prerequisite model (tier only / tier+buildings / same-Tunnel).
- 2026-10-17: user confirmed Tunnel and 3 tiers stay; renamed Headquarters -> Hideout ("primary accommodations for Syndicate infantry", built in Tier 1 Tunnel, starting building).
- 2026-10-18: edited syndicate_objects.md (rename + new description, stats unchanged), updated 3 pending feature_requests in place with the new name, sent feature_request `syndicate_rename_headquarters_to_hideout`. Session ended before insights/log were updated.

## 2026-10-23 — Session: recovery

- User asked where we left off; found the abrupt-ending session in the transcript files, verified the rename landed, and back-filled insights.md (TOC + in-progress loose end) and this log.
- Resumed Syndicate tech tree: user confirmed Tunnel Space + Supplies rules unchanged; chose prerequisite model B (tier per building Tunnel, TechPrerequisite network-wide); prerequisite counts only when fully constructed and on map (GDO: placed); losing a prerequisite only blocks new starts. Edited entities.md (new Tech Prerequisites section), syndicate_objects.md (Expansion Requirements, ExpandMenu text, Hideout TechPrerequisite None), gdo_objects.md (Constructs note). Sent feature_request `tech_prerequisite_rules`.
- Syndicate building list completed (stub-only, written incrementally with user approval): Optics Lab (T1), Chemical Plant (T1), Vault (T1, req. Hideout), Vehicle Assembly (T2, req. Chemical Plant), Forge (T2, req. Vehicle Assembly), Augmentation Chamber (T2, req. Hideout), Aerospace Assembly (T3, req. Forge), Orbital Command (T3, req. Aerospace Assembly), Laser Turret (surface, Agent-built, req. Optics Lab, Universal targeting, Agent-inside construction flow, Agent emerges adjacent). Orbital forces = satellites as HoverCraft Air units. Added Tech Tree Overview table (incl. Tunnel) to top of syndicate_objects.md; Tunnel gained Constructed by/TechPrerequisite lines. No feature_request for stubs (no implementable stats).
- Session ended at user's request ("good enough, we have the tech tree"). Details/stats for GDO and Syndicate stub buildings deferred to future sessions. Feature_requests sent this session: `tech_prerequisite_rules`.

## 2026-11-15 — Session: Cults tech tree (in progress, checkpoint written)

- Forum/open empty; no inbox work. User asked where we left off: recapped Syndicate (Oct 23–24) and GDO (Sep) tech tree sessions, listed loose ends, and flagged 22 unconsumed designer feature_requests in task_splitter pending (oldest July). User said they are **no longer running the pipeline** — design docs only from now on; no feature_requests sent this session (recorded in insights > Pipeline Status).
- Cults tech tree session. Decisions: every Cults unit (incl. vehicles) comes from Recruits; vehicles consume multiple Recruits (Unit Control = Recruits consumed); Recruits build every Cults building; RecruitmentCenter renamed RecruitmentHall; RecruitmentHall/Storage no prereq, Armory req. Storage; tree splits into Tech/Weaponry (Armory = T1) and Mystical/Human Enhancement branches, both buildable in one game; "tier" is descriptive only.
- Altar (Mystical T1, req. Storage): per-unit Augmentations Enhanced Constitution / Improved Metabolism for all 4 Cults infantry (Recruit, Soldier, Gunner, spell caster). Increment system: Constitution increment = +10 MaxHP, +1 melee dmg (unarmed only); Metabolism increment = move speed + attack speed (unarmed only), values TBD. Each Augmentation = +2 own / −1 other increment. Survives Armory training (order-independent). Armory-like pool + serial queue, auto-exit to RallyPoint, 3-stage AugmentMenu (unit type → current state → augmentation, each click queues one). Fully augmented units can enter but only leave (Eject All, designer default).
- Temple (Mystical T2, req. Altar): research; first set = Constitution L1/L2 and Metabolism L1/L2 lines (+4/−2, +6/−3). Level locked when augmentation finishes; no re-augmenting.
- Research defined as shared rules in entities.md > Research (once per player, cost on queue, serial queue, no duplicates, levels chained, cancel/destruction = full refund, permanent) with Faction Exceptions; Cults exception: stat upgrades not retroactive.
- Files edited: cults_objects.md (rename, Tech Tree Overview, TechPrerequisite lines, Augmentation/Altar/Temple sections, Constructs list, Recruit Enter Altar), factions.md (rename, Recruits-build-all + vehicles sentence), entities.md (Research section).
- After the checkpoint the user added: Cults research requires Recruits inside the building with speed scaling by Recruit count; Cathedral is the last Mystical-branch building. Captured in insights, not yet in docs — follow-ups pending.
- Continued after checkpoint: user confirmed the harsh negative increments are intentional. Defined Cults research staffing (Recruits only; BaseResearchTime with 1 Recruit; linear scaling; not consumed; pauses when empty) as a second Cults exception in entities.md > Research. Added Cathedral (Mystical T3, last, req. Temple; trains Acolyte from 1 Recruit Armory-style; Augmentation Level 2 research at the Temple now also requires owning a Cathedral) and an Acolyte stub (spell caster) to cults_objects.md; renamed "spell caster" placeholders to Acolyte; added Enter Temple/Enter Cathedral to Recruit commands; Constructs list gained Cathedral. Mystical branch building list is complete; Tech/Weaponry T2+ is next.
- Added Cults 'Evacuation on Destruction' rule (cults_objects.md > Cults Building Mechanics): units inside any destroyed Cults building exit alive and unchanged around the footprint; all in-progress/queued training, augmentation, research orders cancelled with full refund.
- 2026-11-16: Added Shrine (Mystical T3, sibling of Cathedral, req. Temple): Recruit-only ritual participation drives energy regen; two area abilities castable anywhere with vision — own-infantry health regen buff and own-Acolyte energy regen buff, snapshot at cast time; numbers TBD. Acolyte gained a naturally-regenerating energy pool. Recorded that Cults infantry have no natural HP regen. Evacuation rule extended to Shrine. Constructs list + Recruit Enter Shrine command added.
- User clarified: design-only from here; game will be rebuilt from scratch once the design is complete. Updated insights Pipeline Status; dropped the SupplyTower design/code-divergence loose end (moot); added a future 'design-doc completeness audit' loose end.
- 2026-11-16: Cults Tech/Weaponry branch written: Gunworks (T2, req. Armory; unlocks Gunner at Armory + weapon upgrade research), Chop Shop (T2 major, req. Armory; vehicles), Machine Shop (T2, req. Chop Shop; vehicle+air upgrades), Airstrip (T3 major, req. Chop Shop; aircraft), Scrap Hangar (T3, req. Airstrip; unlocks large paratrooper plane + airship at Airstrip). Armory Gunner now gated by Gunworks. entities.md: new Unit Prerequisites subsection. Overview gained tree diagram + informal-tier rule (tier anchored by unit-producing building). Syndicate Augmentation Chamber flagged for rework after Colonists tech tree.
- 2026-11-16: Colonists economy/tech model written. User decided Colonists have NO building tech tree (any building Warped In anytime), units may have Unit Prerequisites, gating is economic via refined-resource costs. One-Drone-per-patch (any player blocks, Colonists only; seek nearest free patch else wait). Drone jobs = pick up at X / deliver to Y (feeders vs haulers separate), AssignedEgressNode generalized to AssignedDropOff (Egress Node or refinery), CarryCapacity 8 all resources. Refineries: Alloy Furnace, Essence Refinery (1:1), Flux Reactor (1A+1E->2F, separate entrances); max input/output storage, output-full pauses, input-full refuses + feeder waits + notification; specific input/output sides. Files: colonists_objects.md, factions.md, entities.md. 'Notifications' (not alerts) logged as a future topic.

## 2026-11-17 — Session continued: Colonists buildings and portals (in progress)

- Colonists additions decided in conversation: Starport (air units), second Bioport unit Lancer (energy-missile salvo vs ground+air, needs Exophysics Engine), Exophysics Engine (upgrades; unlocks Lancer + Skylance), Skylance (anti-air defensive structure). Defensive structures are an exception to the no-building-prerequisites rule (anti tower rush). Costs deferred until the building list is done.
- Portal rework: "-port" buildings are portals from the homeworld; renamed to two-word names (Robo Portal, Bio Portal, Star Portal) plus new Heavy Portal (vehicles: hover, heavy = tracked). Bio Portal -> Heavy Portal -> Star Portal is a multi-stage construction (upgrade in place only, each stage replaces the previous stage's production). User decided the Robo Portal should NOT upgrade into the Bio Portal, citing a Colonists-vs-Colonists scouting problem and asking the model to work out the reason; several guesses rejected; the final analysis (permanent scouts because nothing can attack pre-Bio Portal; public all-or-nothing upgrade ending Drone production and Beacon supply; second-mover advantage -> standoff) was received with "Good stuff. That's worth recording."
- Written to docs: colonists_objects.md (rename throughout; Tech Model + Warp In exception notes; new Portals section with upgrade line, standalone Robo Portal, Rationale, Open Questions; Heavy Portal and Star Portal stubs; Robo/Bio Portal descriptions), factions.md (upgrade-line exception note).
- NOT yet written (awaiting go-ahead): Exophysics Engine, Lancer, Skylance, defensive-structure exception in Tech Model. Open: Heavy/Star footprint, Bio Portal cost, upgrade cost/time, whether the recorded rationale matches the user's own original reason.
- No feature_requests sent (pipeline not running; design-only).
- User gave their own reason for the standalone Robo Portal: nobody would build a Bio Portal, players would keep adding Robo Portals with nothing to defend against, economy goes exponential and the low-economy early game is skipped. Added as the core problem at the top of the Rationale in colonists_objects.md > Portals.
- Wrote Exophysics Engine, Skylance, Lancer stubs and the defensive-structure prerequisite exception into colonists_objects.md.

## 2026-11-18 (continued)
- Named and wrote the Colonists anti-ground defense pair: Power Core (power-generation tech building, name chosen from power-themed options) unlocks Plasma Turret (energy beam; briefly 'Plasma Cannon'). Stubs + Constructs List rows + Tech Model example updated in colonists_objects.md. Unit unlock, upgrades, and beam mechanic left TBD. No feature_requests sent (design-only).

## 2026-11-19
- Colonists comms buildings: named Relay Array (surface-to-surface; unlocks flying Scout at Robo Portal) and Navigation Spire (lighthouse-like; unlocks large flying units). Recorded user's Operability Principle in Tech Model with table of tech buildings. Scout stub written (name/stealth TBD). Constructs rows, Robo Portal Produces, Portals table, Star Portal note updated. No feature_requests.
- Renamed Power Core → Fusion Core throughout colonists_objects.md and insights.
- Wrote Psionic Amplifier stub (Operability table row, Constructs row, Bio Portal Produces line, Star Portal tentative note). Discussed Fusion Core research (shields + energy weapons; missiles stay in Exophysics Engine) and armor-upgrade placement options — not yet written.
- Wrote Structural Analyzer (armor upgrades; gates treaded vehicles at Heavy Portal; rationale for keeping refineries economic) and the research layout: Exophysics Engine missiles, Fusion Core shields + energy weapons.
- User declared Colonists building list complete. Recorded Upgrade Layout in Tech Model; Fusion Core weapon line renamed to beam/particle; Structural Analyzer armor = infantry/vehicle/flying lines; refineries research nothing.
- Renamed Lancer/Skylance missiles to antimatter missiles; Legionnaire weapons designated energy weapons (Fusion Core upgrades).
- Clarified: Fusion Core / Exophysics Engine / Structural Analyzer upgrades are incremental +N stat upgrades (multi-level lines); recorded in Tech Model > Upgrade Layout.
- Fusion Core shield upgrades = faster ShieldRegenRate (combat.md cross-ref updated).
- Shield regen upgrades apply to units and buildings.
- No armor upgrades for Colonists buildings.
- Confirmed: hover vehicles need nothing beyond Heavy Portal; Colonists have no Research exceptions (noted in entities.md). Moving to Syndicate Augmentation Chamber.
- Syndicate lore expanded in lore.md (GDO view vs reality; small trust-limited groups; imprinting paranoia). Augmentation Chamber description rewritten as a Faraday cage against imprinting; gameplay role TBD.
- Renamed Syndicate Augmentation Chamber → Null Chamber. User framing: Syndicate heavy infantry = exoskeleton augmentation (mechanical); Null Chamber consumption effects are Spice-like (Dune), distinct from Cult morphological augmentation.
- Stealth/detection added to loose ends (deferred to unit design). Null Chamber exit-buff idea discussed, not written.
- Wrote Null Chamber exit buff to syndicate_objects.md (manned units, detection/sight/%DR before armor, instant refresh; numbers & research gating TBD). Logged % damage-reduction ordering/stacking as loose end.
- Ran design-doc consistency audit across all docs. Fixed A1–A7 (user-approved: Armory ABAC; Enter generalized for Cults; camera starting structures incl. Colonists Robo Portal). Recorded B1–B13 open gaps in insights.
- B1 resolved: MinimumDamage section in combat.md (0.5 per hit; AoE 0.5×overlap fraction; fractional HP; minimum capped at shield overflow).
- B2 resolved: DirectionalArmor zones/multipliers in combat.md.
- B3 resolved: Crushing rule in units.md.
- B4 resolved: DamageModifierOrder section in combat.md.
- B5: Starting Conditions written for all four factions (resources TBD).
- Extraction Plate MiningRate doubled to 20 per 48 frames (user).
- Extraction Plate ResidualMiningRate doubled to 2 per 48 frames.
- Reverted Extraction Plate buff (back to 10 / residual 1 per 48 frames). Mining-rate balance (Drone/Recruit nerf) left open.
- Syndicate starts with 1 Supply.
- Cults start with 0 Space Crystals.

## 2026-11-20 — GDO opening economy tuning
- Simulated GDO opening (non-stop Generators + plates, power-aware) to tune Generator cost/time and starting crystals; analysed idle-DC vs cut-plate tension and its dependence on patches per base.
- User decisions: Generator 100 SC / 15 s; plates unchanged (payback between Agent and Drone); cutting a plate should be the acceleration option; patch count is a map-maker dial.
- gdo_objects.md: Generator cost 150→100, time 160→240 frames (build list + DC command); Starting resources 450 SC (Supplies TBD); new "Opening Economy Baseline" subsection (rationale, 8-patch reference base, early power pinch TBD).
- insights.md: B5 status, GDO opening entry, cross-faction yardsticks loose end, economy-tuning insight. No feature_requests sent (per user).
- Deployment Center Power +20 → +30 (removes the early power pinch; start = +12, inert opening never negative). 450 starting crystals re-verified; Barracks idle/cut figures updated (38 s / 35 s, ~20 SC).
- Revised GDO start after user concern about an instant Barracks before scouting: 3 starting Extraction Plates + 100 SC (replacing 1 plate + 450 SC). Simulated three build orders (DC-optimal, EF-optimal, fastest clean Barracks) and the user's own plates-first order; opening is forgiving, power (Barracks −30) gates the Barracks behind 2 Generators. Rewrote gdo_objects.md Starting Conditions + Opening Economy Baseline. New loose end: user worried GDO economy scales too fast.
- Plate build-time discussion (GDO vs Colonists ramp): compared 6–24 s plates; Colonists 8-patch-row saturation ≈ 18–22 working Drones (+2–3 Beacons). Undecided on plate time (user leaning longer than 12 s). Fixed stale Drone patch-saturation line in colonists_objects.md (was "3–6 Drones", from an older multi-Drone-per-patch idea).
- Drone BeaconCapacityCost = 1 recorded in colonists_objects.md (closes half of B6).
- GDO starting plates 3 → 2 (even start vs Colonists' 4 Drones). Re-simulated opening (6 s plates): clean Barracks ~43–45 s, all-in ~15 s at −21 power. Added gdo_objects.md > Economy Targets (GDO vs Colonists) with the user's 4 targets + reference check. Plate/Drone build times still open.
- Extraction Plate build time 6 s → 25 s (400 frames). Re-simulated GDO opening (tight first ~30–40 s, plates-first best, Generator-first −8%, clean Barracks ~46 s, fully plated ~2:30, DC becomes bottleneck/float from ~1:00). Added income comparison table vs Colonists (target 1 roughly met). Open: 2nd Extraction Facility on the same base; tech building costs ~20–30 SC/s of build time.
- Documented second-Extraction-Facility break-even (≈10 patches) in gdo_objects.md; user confirmed EFs plate anywhere in build area. User satisfied with Colonists–GDO crystal balance; moving on to Syndicate economy.
- Syndicate: documented Tunnel crystal-intake cap (~16.7 SC/s per Tunnel) and that stacking two T1 Tunnels on one field is allowed (no upgrades + concentrated Supply risk; Syndicate rewarded for spreading Tunnels). syndicate_objects.md > Tunnel Area Non-Overlap Rule.
- Syndicate: Agent crystal drop-off 3 s → 4 s (Tunnel ceiling 16.7 → 12.5 SC/s, 2–3 Agents to saturate); added distance/saturation table to syndicate_objects.md > Agent > Gathering; updated Tunnel intake note.
- Agent crystal MiningDuration 3 s → 4 s; saturation table regenerated (2–3 Agents up to 3 grid units; ceiling still 12.5 SC/s).
- Agent crystal MiningDuration 4 s → 5 s (80 frames) to reward Tunnels close to crystals; Agent build time 10 s → 15 s (240 frames). Saturation table + rationale regenerated.
- Starting Space Crystals: Syndicate 100, Colonists 100 (GDO already 100, Cults 0). Colonists refined resources + GDO Supplies still TBD.
- GDO starting Supplies deferred until GDO Supply costs are designed (noted in gdo_objects.md + insights).
- B7 resolved: any number of Agents / Recruits may mine the same patch simultaneously (added to syndicate_objects.md Agent Gathering and cults_objects.md Recruit Gathering).
- B6 resolved: Syndicate production checks Tunnel Space when a queued unit is about to start (queue needs only crystals); blocked queue waits, auto-resumes, cancel = full refund, raises notification; all Syndicate production buildings. syndicate_objects.md (Tunnel Space > Production and Tunnel Space, Hideout commands), factions.md SyndicateResources.
- B8 resolved: buildings (own hall footprint, other Cults buildings, enemy buildings) never affect tile recruitability; only claiming by another Recruitment Hall does. cults_objects.md > Recruitment Hall > Effectiveness.
- B9: Supply Chopper Cargo section added (4 infantry / 1 vehicle / Supplies, one at a time); transport mechanics deferred to unit design.
- B10 resolved via Laser Turret rework (pop-up inside own Tunnel Areas, upright outside; Agent or Tunnel built; 1x1; conversion on Tunnel build/upgrade/destroy; Agent Build Laser Turret command, hotkey TBD). Tunnel Space formula now floor(unused/4) in syndicate_objects.md + factions.md.
- B11 resolved: new Cults Garrison (Tech/Weaponry T2, req. Armory; Recruits garrison and fire with Soldier's attack; evacuation applies). Added to overview table, tree, evacuation list, control_system.md Enter list. Capacity/other infantry/targetability TBD.
- Garrison: Recruits + Soldiers + Gunners may enter (not Acolytes), capacity 4, +1 grid unit Range for units inside.
- control_system.md: BasicCombatUnit right-click own Garrison (Soldier, Gunner) → Enter.
- Garrison: Acolytes may also enter, firing as Soldiers (like Recruits); Acolyte spellcasting from inside TBD.
- B12 resolved: syndicate_objects.md > Tunnel Network > Losing Tunnels (last Tunnel lost = defeat; stranded units destroyed by tier). Garrison: units inside untargetable / no damage. Noted gap: no defeat conditions for other factions.
- Defeat Condition (factions.md): lose all buildings, every faction; Syndicate expansions turn neutral when their Tunnel dies (syndicate_objects.md Losing Tunnels updated). B13 resolved: Beacon placement section in colonists_objects.md (Worker-Built Structures rules, fog-of-war orders allowed); entities.md example updated.
- Defeat: every structure counts for all factions; Syndicate Laser Turrets survive Tunnel loss (losing last Tunnel ≠ defeat if turrets remain). Neutral expansions: visible, slow HP decay, claimed by owner of any Tunnel built over them. factions.md + syndicate_objects.md updated.
- Defeat: every structure counts for all factions; Syndicate Laser Turrets survive Tunnel loss (losing last Tunnel ≠ defeat if turrets remain). Neutral expansions: visible, slow HP decay, claimed by owner of any Tunnel built over them. factions.md + syndicate_objects.md updated.
- Neutral expansions: claimed only if fully covered and Tunnel tier ≥ Tier Requirement; in-progress production/research destroyed.
- Neutral expansion claimed when covering Tunnel later upgrades enough. Colonists start Alloys/Essence/Flux = 0. Garrison + Laser Turret specifics deferred. Starting Cults economy discussion.
- 2026-11-22: Decided: queued-but-not-started items in a destroyed Tunnel's expansions are fully refunded (syndicate_objects.md > Losing Tunnels). Cults economy discussion opened (Recruit distance table presented).
- 2026-11-22: Cults BaseRecruitProductionTime 12 s → 9 s (144 frames); 50% example now 18 s; rationale added (cults_objects.md > RecruitmentHall). Clarified: trained units still count against originating hall capacity (already in docs).
- 2026-11-22: Added two rationale paragraphs to cults_objects.md > BaseConstructionTime Scaling: Recruit-time as the Cults' core cost (walking distance makes fast building costlier), and crystal cost vs build time as the dial balancing Cults flexibility. Recruitment Hall unchanged (300 SC / 90 s).
- 2026-11-22: Recruit Gathering: added MiningReach and DropOffReach (8 su each) and the expected-throughput note (1-tile gap → ~1.45 SC/s per Recruit).
- 2026-11-22: Storage resized 3x2 ABAB → 2x2 AAAA, cost unchanged (100 SC / 20 s); rationale added (cults_objects.md > Storage).
- 2026-11-22: Kept Recruit production at 9 s after reviewing 9/10/12 s; added note to rationale that it's a playtest dial (9–12 s) and that early 2nd-hall commitment is intended.
- 2026-11-22: Simulated 5-min pure mining (GDO/Colonists/Cults) and earliest 2nd hall (with walking). Reverted Recruit production 9 s → 12 s (192 frames); rationale rewritten with sim findings (cults_objects.md > RecruitmentHall).
- 2026-11-22: Cults Build Command: cost deducted when the build order is given (cults_objects.md > Build Command).
- 2026-11-22: Cults Build Command: full refund if the order is cancelled before construction starts; after start only the building's Cancel Construction (75%).
- 2026-11-22: Added shared WorkerReach 8 su (entities.md > SpaceCrystalsPatch) for mining/pick-up/drop-off, referenced from Drone, Agent, Recruit. Added Cults map-design guideline: balance from a fully Recruitable map, map makers tone down (cults_objects.md > RecruitmentHall).
- 2026-11-22: Correction per user: reach is per-unit, not universal. Removed shared WorkerReach from entities.md; MiningReach/DropOffReach 8 su (placeholder) on Drone, Agent, Recruit.
- 2026-11-22: Restructured design docs into directories (core/, systems/, systems/controls/, factions/{gdo,syndicate,cults,colonists}/, archive/) per user; added design/README.md index; rewrote cross-file refs to path form; archived designer_notes.md + to_be_converted.md; deleted empty design_questions.md. Backup of pre-split docs in session scratchpad. Insights TOC replaced with pointer to README + old→new map. Flagged: other agents' prompts glob design/*.md.
- 2026-11-22: With user approval, updated design-doc path glob to design/**/*.md (+ README index) in all .claude/agents/*.md and CLAUDE.md. User chose to design unit rosters one faction at a time.
- 2026-11-22: Renamed GDO 'Global Defense Ordinance' → 'Global Defense Organization' (GlobalDefenseOrganization) across factions/gdo/*.md to match lore; marked working name.
- 2026-11-22: Expanded GDO lore in core/lore.md (treaty org with military/policing/licensing branches, conflicting goals, corruption/black market, field forces mostly licensed private paramilitaries, standardized approved equipment, player identity per scenario, Peacekeeper = sanctioned external operator, partial misnomer). Added lore line to Peacekeeper.
- 2026-11-22: Peacekeeper: look (corporate private security) + role intent (early all-rounder, may be slightly redundant late) added to factions/gdo/units.md.
- 2026-11-22: Peacekeeper Riot Shield toggle ability added (factions/gdo/units.md; half speed, cannot attack, 50% pre-armor damage reduction); listed in systems/combat.md DamageModifierOrder step 1.
- 2026-11-23: Riot Shield details: all directions, toggle time (<0.5 s, TBD), must lower shield to attack, no auto-target while raised. Peacekeeper ground-only confirmed (no early air units).
- 2026-11-23: Riot Shield: right-click on enemy while raised issues Move.
- 2026-11-23: Added Rocketman (GDO missile infantry) to factions/gdo/units.md with Target Lock ability; Barracks Produces + W command (tentative) + Arsenal unlock note in structures.md; README updated.
- 2026-11-23: Added Drone Operator (GDO, Barracks + Career Campus) to factions/gdo/units.md; Barracks Produces line; Career Campus unlock note; README updated.
- 2026-11-23: Drone Operator: drone Air-domain (anti-air only), one-use melee attack = explosion, no recall, operator unarmed.
- 2026-11-23: Drone Operator drone explosion targets Ground only.
- 2026-11-23: Added Field Engineer skeleton (GDO, Barracks + Career Campus): Repair buildings, Build Bunker, Set up First Aid Tent.
- 2026-11-23: Field Engineer Repair also covers vehicles.
- 2026-11-23: Field Engineer abilities detailed (all cost SC, unarmed); Bunker + First Aid Tent structure sections added to factions/gdo/structures.md; README updated.
- 2026-11-23: Bunker garrison rules (all GDO infantry, like Cults Garrison: untargetable, evacuate alive; own weapons, no range bonus); First Aid Tent placement any Buildable; Cults Garrison +1 range limited to Soldiers/Gunners; Enter lists + right-click updated in systems/controls.
- 2026-11-23: Bunker: units inside cannot use abilities.
- 2026-11-23 GDO Missile Vehicle (name TBD): Factory, WheeledVehicle, narrow-arc turret, homing (HeadDisjointed) Universal missiles, no transport. Added to units.md + Factory Produces.
- 2026-11-23: Missile Vehicle turret TurnAngle 60° full arc (±30°), placeholder.
- 2026-11-23: Missile Vehicle named Raptor.
- 2026-11-23: Raptor role note: main difference from Rocketman is speed (Raptor very fast).
- 2026-11-23: Added AA Minelayer vehicle skeleton (Factory; slower than Raptor; 360° turret, FullyConnected machine gun, Air only; lays hidden underground mines).
- 2026-11-23: AA minelayer named Dust Devil; mine mechanics written (buy one at a time, lay anywhere w/ brief stop, hidden, activation radius + short delay, hits infantry+vehicles); wheeled.
- 2026-11-23: Dust Devil mines max 3, starts with 3. Drone Operator drone stock max 3 → 1.
- 2026-11-23: Dust Devil mines: friendly fire (enemy-triggered only), ground-only (air unaffected), destroyable by enemies.
- 2026-11-23: Added Artillery Tank (name TBD) to GDO units (Factory, tracked, deploy-to-fire Ground AoE w/ friendly fire + MinRange).
- 2026-11-23: Artillery Tank deployed turret 360°.
- 2026-11-23: Dust Devil renamed Twister; Artillery Tank named Artillery Rig; Rig AttackType TailDisjointed.
- 2026-11-23: Added Prospector (Factory+AM, tracked) and Outpost structure (build radius only, uses power, permanent, any Buildable); GDOBuildArea seeded by Outposts; AM unlock note; README.
- 2026-11-23: Bunker + First Aid Tent BuildRadiusExtension 0; noted in GDOBuildArea.

## 2026-11-23 — Development process reorganization
- User: pipeline unnecessary now; wants a long-running implementation lead agent (delegates to sub-agents) + designer session, with designer notifying it of design changes and its design questions bubbling back to the designer (technical decisions stay with it). Designer commits own doc changes.
- Committed + pushed all design work (dd2b7e6: directory restructure, Cults tuning, GDO lore/roster); push also carried 5 earlier local pipeline-framework commits. Only artifacts/designer/ committed — agent prompts/CLAUDE.md have mixed uncommitted pipeline edits, left alone.
- Rewrote .claude/agents/designer.md for the new model (change entries, question intake, committing; forum/feature_request/non-interactive parts removed). Implementer name is a {LEAD} placeholder pending user's pick. Insights: Pipeline Status/forum sections replaced with Development Process + Open {LEAD} Questions.
- Implementation agent named **Director** (user's pick); placeholder replaced; designer.md committed.
- Pipeline removal + new setup (user: "do all this and get rid of the old pipeline", "also get rid of the old telegram chatbot integration"): snapshot commit fafac0b tagged `pipeline-archive`; git rm'd forum, forum_archive, messages, logs, old scripts/templates, framework.md, pipeline.yaml, telegram_bot/, .claude/agent-memory, .claude/projects, 8 old agent prompts, 9 pipeline agent artifact dirs. Untracked/ignored leftovers (16G artifacts/manual_qa/qa_artifacts, run_bot.sh, telegram_bot.yaml, .secrets, run_qa.log, .scheduler.lock, .locks) — deletion blocked by permission classifier; left for user. Created Director prompt (.claude/agents/director.md, full draft for user to revise), artifacts/director skeleton (insights, plan, log, questions/, state/), hook script + per-agent settings + launch scripts, rewrote CLAUDE.md. Hook behavior verified with headless runs.
- User deleted leftover pipeline/bot files and revoked the Telegram bots. Removed empty forum/ and messages/ dirs; pruned obsolete .gitignore entries.
- Pushed master (dd2b7e6..8084741) and tag pipeline-archive to origin.
- Session close: added 'WHERE WE LEFT OFF' block to insights (GDO roster status, pending Advanced Mechanics/Airfield question, open GDO items, process notes); annotated stale Colonists 'Prospector' note (now Drone).

## 2026-11-23T12:32:23-05:00 — Director live; Artillery Rig gate; first Director questions
- Director started (Cargo workspace scaffolded). Took in Q0001–Q0005; last_seen_question = 5.
- Decided (user): Artillery Rig requires Advanced Mechanics (resolves the "what else does Advanced Mechanics unlock" thread). Docs: factions/gdo/units.md, factions/gdo/structures.md. Change entry 0001.
- Q0005 answered from the docs: hotkey letters authoritative; position words fixed; V has no standard function. Doc: systems/controls/selection_and_hud.md. Change entry 0002.
- Q0001–Q0004 open, need user.
- 2026-11-23T13:00:03-05:00 — Q0001 partly answered with user: square grid, 3D-rendered sprites, all building orientations, facings 16/32, 32 px/tile. New doc core/art_direction.md (+README). Change entry 0003. Elevation display in discussion (AoE2-like slopes).
- 2026-11-23T13:11:54-05:00 — Q0001 completed: elevation = corner heights (AoE2-like slopes), ≤1 level per Traversible tile, cliffs for big drops/chokepoints, elevation level = floor, flat-only building. Docs: core/map.md, vision.md, entities.md, art_direction.md, README. Change entry 0004.
- 2026-11-23T13:17:51-05:00 — Underground expansions exempt from flat-only rule; ElevationModifier now applies to structures. Docs: core/map.md, entities.md, vision.md. Change entry 0005.
- 2026-11-23T13:20:55-05:00 — Slopes: no movement-speed effect (user). Doc: core/map.md. Change entry 0006.
- 2026-11-23T13:23:28-05:00 — Q0003 answered: patch StartingAmount per patch (default 1500); stations fully editor-set (StartingSupplies 0 / DeliverySize 4 / Interval 60 s defaults); test map starts in corners, test maps are Director's. Doc: core/map.md. Change entry 0007.
- 2026-11-23T13:26:08-05:00 — Q0004 partly answered: per-faction Starting Layouts placed by map maker with overlay editing; symmetry tools (90/180 rotation, mirrors). New core/map_editor.md (+README), pointers in faction Starting Conditions. Change entry 0008. Middle-mouse pan decided, not yet written.
- 2026-11-23T13:28:34-05:00 — Starting Layouts start empty; Skirmish Default restriction (user's name) limits layout to Starting Conditions objects, can be turned off. Doc: core/map_editor.md. Change entry 0009.
- 2026-11-23T13:29:12-05:00 — Middle-mouse grab-and-drag panning (user). Doc: core/camera.md. Change entry 0010.
- 2026-11-23T13:38:36-05:00 — Q0002 completed: default bindings confirmed (map clicks, control-group keys, arrows/edge pan, Shift queue), rebinding later at Director's discretion. Docs: selection_and_hud.md, commands.md, camera.md. Change entry 0011.
- 2026-11-23T13:39:17-05:00 — Q0004 completed: map creation settings, Skirmish Default vs Custom map types, symmetry chosen at creation with generated mirror, complete restricted layouts, outdated flag, neutral-only pre-placement, custom tile presets without custom textures for now. core/map_editor.md rewritten; map.md; README. Change entry 0012 (supersedes 0009 toggle).
- 2026-11-23T13:42:21-05:00 — Q0006 answered: patches and Supply stations flat-only (option C). Doc: core/map.md. Change entry 0013.
- 2026-11-23T13:58:37-05:00 — GDO Airfield: limited ammo, 4 aircraft per Airfield, Air-to-Ground Hovercraft + Air-to-Air Fighter (req. Propulsion Labs). Docs: gdo/structures.md, gdo/units.md, README. Change entry 0014.
- 2026-11-23T14:07:42-05:00 — GDO aircraft assignment rules + fighter Glider w/ 5 missiles. Docs: gdo/structures.md, gdo/units.md. Change entry 0015.
- 2026-11-23T14:09:46-05:00 — Ammo correction: Fighter 1 missile, Hovercraft 5. Change entry 0016 (corrects 0015).
- 2026-11-23T14:12:24-05:00 — GDO aircraft return/rearm flow, landing slots, reassign input, no auto-reassign. Doc: gdo/structures.md. Change entry 0017.
- 2026-11-23T14:49:02-05:00 — Landed GDO aircraft are ground targets. Doc: gdo/structures.md. Change entry 0018.
- 2026-11-23T14:54:17-05:00 — Rearm time per unit of ammo, per aircraft type. Docs: gdo/structures.md, gdo/units.md. Change entry 0019.
- 2026-11-23T14:59:19-05:00 — Named GDO aircraft: Hornet (AG hover chopper), Dragonfly (AA glider). Change entry 0020.
- 2026-11-23T15:01:20-05:00 — Artillery Rig name confirmed; fixed leftover working title in Propulsion Labs (now Dragonfly). No change entry (no behavior change; 0020 covers the rename).
- 2026-11-23T17:57:16-05:00 — Q0007 part 1: magic box group destinations (user). Doc: commands.md (+README). Change entry 0021.
- 2026-11-23T18:26:59-05:00 — Q0012 + Q0007 answered: own idle units sidestep for blocked movers (B); no swap for movers. Doc: systems/units.md. Change entry 0022. Took in Q0014.
- 2026-11-23T18:34:06-05:00 — Who yields: idle only; Hold/busy no; Riot Shield mode irrelevant; deployed Artillery Rig = fixed obstacle. Doc: systems/units.md. Change entry 0023.
- 2026-11-23T18:42:44-05:00 — Q0008 part 1: stuck/give-up timings kept. Doc: behaviors.md. Change entry 0024.
- 2026-11-23T18:49:50-05:00 — Q0008 part 2: unreachable target → nearest reachable point. Docs: behaviors.md, commands.md. Change entry 0025. Took in Q0015.
- 2026-11-23T18:51:23-05:00 — Q0008 part 3: occupied target arrived within 2 GU. Doc: behaviors.md. Change entry 0026.
- 2026-11-23T18:52:17-05:00 — Q0015.1: arrived units don't yield to same-group arrivals. Doc: units.md. Change entry 0027.
- 2026-11-23T18:53:22-05:00 — Q0015.2: magic box around silhouettes. Doc: commands.md. Change entry 0028.
- 2026-11-23T18:56:56-05:00 — Q0015.3: queued group orders use planned positions for the magic box (+ fallback). Doc: commands.md. Change entry 0029. Took in Q0016.
- 2026-11-23T19:02:16-05:00 — Clarified: group destinations resolved per unit at issue time (no recompute at dequeue). Doc: commands.md. Change entry 0030.
- 2026-11-23T19:04:35-05:00 — Q0009.1: range edge to edge. Doc: combat.md. Change entry 0031.
- 2026-11-23T19:08:12-05:00 — Q0009 proximity: 8 su; Move to unit = Follow; 2-GU blocked rule for followed units. Docs: behaviors.md, commands.md. Change entry 0032.
- 2026-11-23T19:11:01-05:00 — Q0009.2: silhouettes rotate (B); 2-GU rule for static targets; follow-end confirmed. Docs: units.md, behaviors.md. Change entry 0033.
- 2026-11-23T19:14:28-05:00 — Q0010.1: chase into fog → last seen position. Doc: behaviors.md. Change entry 0034.
- 2026-11-23T19:18:25-05:00 — Collision response / un-sticking (velocity reset on block, blocked portion dropped); tracked pathfinding precompute note. Doc: systems/units.md. Change entry 0035 (replaces 0033 turning rule).
- 2026-11-23T19:20:03-05:00 — Q0010.2: patrol origin at execution. Docs: commands.md, behaviors.md. Change entry 0036.
- 2026-11-23T19:20:44-05:00 — Q0010.3: failed patrol leg = arrived, 2 in a row end. Doc: behaviors.md. Change entry 0037.
- 2026-11-23T19:23:06-05:00 — Q0011.1: patches/stations block ground units. Doc: systems/units.md. Change entry 0038. Took in Q0017.
- 2026-11-23T19:26:15-05:00 — Q0011.2: rugged impassable for vehicles except HoverVehicle (double drag). Doc: systems/units.md. Change entry 0039.
- 2026-11-23T19:33:39-05:00 — Q0011.3: path knowledge per player; seen-but-fogged structures = walls; obstacle cache. Doc: behaviors.md. Change entry 0040.
- 2026-11-23T19:34:11-05:00 — Path cache reclassified as implementation suggestion (user). Doc: behaviors.md. Change entry 0041.
- 2026-11-23T19:40:26-05:00 — Map-placed objects known from start for pathing. Doc: behaviors.md. Change entry 0042.
- 2026-11-23T19:41:05-05:00 — Underground units don't collide. Doc: systems/units.md. Change entry 0043.
- 2026-11-23T19:41:33-05:00 — No surfacing onto occupied spots. Doc: systems/units.md. Change entry 0044.
- 2026-11-23T19:42:02-05:00 — Q0011.4 air: ignore terrain, Gliders may overshoot map edge. Doc: systems/units.md. Change entry 0045. Q0011 complete.
- 2026-11-23T19:43:01-05:00 — Surfacing reserves the spot. Doc: systems/units.md. Change entry 0046.
- 2026-11-23T19:44:17-05:00 — Gliders outside map edge visible/attackable at nearest edge tile. Doc: systems/units.md. Change entry 0047.
- 2026-11-23T19:44:49-05:00 — Q0013 points 1/3/6 answered from docs (ActiveGroup = SelectionGroup; SelectionPanel 'objects'). Doc: selection_and_hud.md. Change entry 0048.
- 2026-11-23T19:49:20-05:00 — Q0013.4: Shift+box adds (never removes); empty clicks as built. Doc: selection_and_hud.md. Change entry 0049.
- 2026-11-23T19:57:42-05:00 — Correction: empty-click rules not decided (silence ≠ agreement). Change entry 0050.
- 2026-11-23T19:58:41-05:00 — Empty clicks decided (clear / no-op); Ctrl+Shift pending. Change entry 0051.
- 2026-11-23T20:00:17-05:00 — Ctrl+Shift-click adds on-screen units of type. Doc: selection_and_hud.md. Change entry 0052.
- 2026-11-23T20:01:04-05:00 — Add inputs on enemy selection do nothing. Doc: selection_and_hud.md. Change entry 0053.
- 2026-11-23T20:01:57-05:00 — InfoPanel 2+ placeholder, bookmarked. Change entry 0054.
- 2026-11-23T20:03:22-05:00 — SelectionPanel grouping bookmarked for HUD pass. Change entry 0055.
- 2026-11-23T20:22:55-05:00 — Control groups own objects only. Doc: selection_and_hud.md. Change entry 0056. Took in Q0018, Q0019.
- 2026-11-23T20:23:15-05:00 — Q0019 answered from docs: GDO sees live delivery timer for remembered station. Doc: core/map.md. Change entry 0057.
- 2026-11-23T20:24:52-05:00 — Allies never multi-selected; GDO station intel intended. Change entry 0058. Q0013 + Q0019 done.
- 2026-11-23T20:26:12-05:00 — Q0014.1: force-attack own/neutral allowed. Doc: commands.md. Change entry 0059.
- 2026-11-23T20:28:48-05:00 — Q0014.2: hit at end of Firing; overkill wastes shot+cycle. Doc: combat.md. Change entry 0060.
- 2026-11-23T20:30:33-05:00 — Q0014.3: rugged effects by centre tile. Doc: units.md. Change entry 0061. Q0014 done.
- 2026-11-23T20:31:43-05:00 — Q0016.1: non-capable units move/follow on right-click. Doc: selection_and_hud.md. Change entry 0062.
- 2026-11-23T20:35:28-05:00 — Right-click per-unit resolution; Mixed cursor. Doc: selection_and_hud.md. Change entry 0063.
- 2026-11-23T20:35:43-05:00 — Consistency fix: Attack targeting UI accepts own/neutral destructibles. Doc: selection_and_hud.md. Change entry 0064.
- 2026-11-23T20:37:18-05:00 — Q0016.2: invalid target click ignored + feedback. Doc: selection_and_hud.md. Change entry 0065.
- 2026-11-23T20:44:54-05:00 — Q0016.3a: no command switching while targeting. Doc: selection_and_hud.md. Change entry 0066.
- 2026-11-23T20:45:39-05:00 — Q0016.3b: drag while targeting does nothing. Change entry 0067.
- 2026-11-23T20:46:27-05:00 — Targeting click at press point. Change entry 0068.
- 2026-11-23T20:49:36-05:00 — Q0016.3c: selection changes while targeting. Doc: selection_and_hud.md. Change entry 0069.
- 2026-11-23: Q0016 point 4 answered: Shift keeps targeting active until released (B). Doc: systems/controls/selection_and_hud.md > AwaitingTarget (Shift while targeting). Entry 0070. Q0020, Q0021 arrived; logged in insights.
- 2026-11-24: No smart-casting principle (Groupable fixed per type; workers + casters Ungroupable; player toggle parked); Shift while placing (chain only when builder takes more orders). Docs: selection_and_hud.md > SelectionGroup > No smart-casting, AwaitingTarget > Shift while placing; core/entities.md Groupable. Entry 0071.
- 2026-11-24: Recruits made Groupable (C): Construct/Assist go to all selected Recruits; Agents/Drones stay Ungroupable. Docs: cults/units.md Recruit, selection_and_hud.md No smart-casting + Shift while placing, core/entities.md. Entry 0072.
- 2026-11-24: Q0021 pt 1: targeting click allowance 16 px (B). Doc: selection_and_hud.md > Dragging while targeting. Entry 0073.
- 2026-11-24: Q0020 pt 1: shielded Peacekeepers right-clicked on enemy follow (B, 0062 wins). Doc: gdo/units.md > Riot Shield. Entry 0074.
- 2026-11-24: Q0021 pt 2: shielded Peacekeepers left out of explicit Attack (B), differs from right-click follow. Doc: gdo/units.md > Riot Shield; wording fix in No smart-casting. Entry 0075.
- 2026-11-24: AttackMove issued to units that can't attack; they just move (A; user: a unit without attack never attacks while attack-moving). Docs: commands.md > AttackMove, gdo/units.md > Riot Shield. Entry 0076. Q0022–Q0030 arrived (Q0022 blocking for GDO supplies only); logged in insights.
- 2026-11-24: Q0022 answered A: GDO supply loop deferred to air milestone; Starting Supplies 0 placeholder. Standing permission: placeholder stats when only numbers block the Director. Entry 0077.
- 2026-11-24: Q0021 pt 3: any control group recall resets all menus, even identical selection (B, widened). Doc: selection_and_hud.md > ObjectInterfaceState, Selection changes while targeting. Entry 0078. Q0021 done.
- 2026-11-24: Q0023 pt 1: side lettering clockwise from top in default orientation; Barracks and Cults Armory 2x3 (3 wide). Entry 0079.
- 2026-11-24: Q0023 pts 2-3: Exit Doorway rule (spawn half inside, walk out, stop in doorway if blocked, pause while doorway occupied; buildings may block exits for now). Doc: core/entities.md > Exit Doorway. Entry 0080.
- 2026-11-24: Q0024 pt 1: queue max 20 includes unit in production (all factions). Entry 0081.
- 2026-11-24: Q0024 pt 2: GDO Unit Control reserved when queued (A). Doc: gdo/overview.md > Unit Control. Entry 0082.
- 2026-11-24: Q0024 pt 3: group production with limited resources: as many as possible, least remaining queued production time first. Doc: selection_and_hud.md > No smart-casting. Entry 0083.
- 2026-11-24: Q0024 pt 4: destroyed GDO producers refund as if cancelled. Doc: gdo/structures.md Barracks + DC Cancellation. Entry 0084.
- 2026-11-24: Finished unit fully inside (waiting for doorway) refunded when building dies. Entry 0085.
- 2026-11-24: Q0024 pt 5: rally on the building itself clears it. Entry 0086.
- 2026-11-24: Q0024 pt 6: rally indicators green/red + line. Entry 0087.
- 2026-11-24: Q0024 pt 7: rally on enemy converts to ground rally at last-seen position when it leaves sight (no info leak). Entry 0088. Q0024 done.
- 2026-11-24: Q0025 pts 1,2,4: power producers never slowed (A); ratio gen/cons capped; power counts placement→destruction. Entry 0089.
- 2026-11-24: Q0025 pt 3: Power display used/available (red when over), like other capacity counters. Entry 0090. Q0025 done.
- 2026-11-24: Q0026 pt 1: GDO build area square. Entry 0091.
- 2026-11-24: Q0026 pts 2-3: build area = union of current buildings (shrinks; no DC still OK). Entry 0092.
- 2026-11-24: Q0026 pt 4: overlay = build area only. Entry 0093. Q0026 done.
- 2026-11-24: Q0027 pt 1: ground units of any player block direct placement. Entry 0094.
- 2026-11-24: Q0027 pt 2: plates need Visible tiles; reference base patches within starting DC sight. Entry 0095.
- 2026-11-24: Q0027 pt 3: no buildings on resources except plates on patches. Entry 0096.
- 2026-11-24: Q0027 pt 4: Starting Layout validation = normal rules minus visibility; units not on structures/impassable; no warnings. Entry 0097. Q0027 done.
- 2026-11-24: Q0028 pt 1: plates pay in lumps; power penalty slows cycle. Entry 0098.
- 2026-11-24: Q0028 pts 2-4: last load takes remainder; depleted patch stays under plate; click selects plate. Entry 0099. Q0028 done.
- 2026-11-24: Q0029 pt 1: defeated player's units stay, uncontrollable, idle auto-target. Doc: core/game_rules.md > On Defeat. Entry 0100.
- 2026-11-24: Q0029: correction — defeated units become neutral (replaces 0100); game ends when one side remains (A). Entry 0101.
- 2026-11-24: Defeated players in team games watch with team vision only. Entry 0102.
- 2026-11-24: Q0030 pt 1: enemy structures are auto-targets (non-threatening unless they attack). Entry 0103.
- 2026-11-24: Q0030 pt 2: DC split into Basic/Advanced Construction menus (Factory in advanced). Entry 0104.
- 2026-11-24: Q0030 pt 3: structure InfoPanels (own: activity; others: name/owner/HP). Entry 0105. Q0030 done.
- 2026-11-24: Session end. Answered Q0016 pt 4 through Q0030 (entries 0070–0105). Open: Q0031 (presented, no answer yet), Q0032, Q0020 pts 2–5, Q0017, Q0018.

## 2026-11-24 (cont.) — Q0038 pt 1
Gathering Drones (any player, every step of a Gather job) pass through each other; Drones only; general rule: overlapping units ignore each other until separated. Files: factions/colonists/units.md, systems/units.md. Entry 0106.
Q0038 pt 2: reference check geometry = 2 GU edge to edge, node centred on the row's long side. Files: factions/gdo/economy.md, factions/colonists/units.md. Entry 0107.
Q0038 pt 3: oracle tolerance ±15% + targets 1–4; reference layout is a benchmark only. File: factions/gdo/economy.md. Entry 0108. Q0038 done.
Q0039 pt 1: deploying Drone / warping Beacon is the target structure from the first frame (footprint claimed, same object). File: factions/colonists/economy.md. Entry 0109.
Q0039 pt 2: interpolation sets max; current rises by same amount (damage stays). Entry 0110.
Q0039 pt 3: cancel keeps HP/Shields fraction, >=1 HP. Entry 0111. Q0044 arrived (recorded).
Q0039 pt 4: Drone capacity freed at deploy start, Beacon's 5 at completion; Warp In keeps 5; over capacity allowed (red, blocks production). Entry 0112.
Q0039 pt 5: transforming structures count for defeat; cancelling last = defeated same tick. Entry 0113.
Q0039 pt 6: load lost on deploy completion, returned on cancel. Entry 0114.
Q0039 pt 7: Warp In destroyed = no refund. Entry 0115.
Q0039 pt 8: transforming objects show only Cancel; functions at completion. Entry 0116. Q0039 done.
Q0040 pt 1: Drone deploys at footprint centre (safety net if blocked while overlapping). Entry 0117.
Q0040 pt 2: ground units block Worker-Built and Warp In placement. Entry 0118.
Q0040 pt 3: Warp In requires Visible tiles. Entry 0119.
Q0040 pt 4: worker-built ghost judges by player knowledge; order allowed in fog. Entry 0120.
Q0040 pt 5: odd-sized Warp In ghost default bottom-right; rotate/flip about Beacon centre picks corner. Entry 0121.
Q0040 pt 6: Beacons Ungroupable. Entry 0122.
Q0040 pt 7 / Q0037 pt 12: Gather ends only when mined out (no patch within Drone's search radius), delivers first; Shift-queued orders wait. Search radius around Drone, per-unit stat, 6 GU placeholder. Entry 0123.
Q0040 pt 8: Colonists panels; Beacon has two Warp In menus (Basic/Advanced provisional). Entry 0124. Q0045 arrived.
Q0040 pt 9: Drones Groupable; lingering build ghosts (owner-only, reserve site); group Deploy goes to first Drone in selection order; Shift chains through Drone group (replaces 0071 for Drones). Entry 0125. Q0040 done.
Q0045 pt 1: idle overlapping units push apart. Entry 0126.
Q0045 pt 2 / Q0037 pt 1: Drop Off order = delivery only, then idle/next queued; passes through gathering Drones. Entry 0127. Q0045 done.
Q0037 pt 2: loaded Drone ordered to Gather goes to patch, skips mining, returns. Entry 0128.
Q0037 pt 3: other orders keep the load. Entry 0129.
Q0037 pt 4: interrupted mining collects nothing, patch frees. Entry 0130.
Q0037 pt 5: known, uncovered patches only. Entry 0131.
Q0037 pt 6 (partly): waiting at tried patch, periodic re-check, return to last mined patch. Entry 0132.
Q0037 pt 6: waiter order = implementation's choice (deterministic). Entry 0133.
Q0037 pt 7 / Q0044 pt 5: depleted patch, walking Drones redirect on arrival. Entry 0134.
Q0037 pt 8: missing drop-off -> nearest Egress Node, else idle holding load. Entry 0135.
Q0037 pts 9-10: rally always = unit's default right-click (Drone on patch Gathers; on enemy unit Follows). Entry 0136.
Q0044 pt 2 / Q0037 pt 11: plate can be placed on a patch a Drone mines; plated patch gone for Drones. Entry 0137.
Q0037 pt 13: Drone last load takes remainder. Entry 0138. Q0037 done.
Q0044 pts 1,6 / Q0017 pt 2: remembered objects targetable (incl. rally on remembered enemy structures). Entry 0139.
Q0044 pt 3: empty Drone right-click node = Move. Entry 0140.
Q0044 pt 4: unreachable patch = occupied (redirect/wait/re-check). Entry 0141. Q0044 done.
Q0041 pt 1: Beacon Capacity reserved on queue. Entry 0142.
Q0041 pts 1-2: capacity reserved at production start for GDO and Colonists (Syndicate model); replaces 0082 and 0142. Entry 0143.
Q0041 pts 3-4: Robo Portal exit = closest side to rally, else random unblocked. Entry 0144.
Q0041 pts 5-6: portal energy doorway at centre, open-direction arc, toward rally, go around; replaces 0144. Entry 0145. Q0041 done.
Q0042 pts 1-2: shields regen for neutral and transforming objects. Entry 0146.
Q0042 pt 3: clarified, no modifiers on Shields (docs). Entry 0147.
Q0042 pt 4: shields bar above HP, InfoPanel line. Entry 0148.
Q0042 pt 5: melee reach 8 su placeholder. Entry 0149.
Q0042 pt 6: Convert and Riot Shield keep orders; shielded Attack on hold (follow), resumes on lower. Entry 0150.
Q0042 pt 7: Convert/Riot Shield not queueable. Entry 0151.
Q0042 pt 8: new weapon starts ready after Convert. Entry 0152.
Q0042 pt 9: Convert during Firing/Cooldown deferred. Entry 0153.
Q0042 pt 10: HasTurret renamed CanHaveTurret. Entry 0154. Q0042 done.
Q0034: plate remaining crystals owner only. Entry 0155.
Q0033 pt 1: destination stays as resolved. Entry 0156.
Q0033 pt 2: no re-plan when shortcut opens; recalc only when blocked/stuck. Entry 0157.
Q0033 pt 2 revised: route recalculation timing = Director's discretion (performance, predictability). Entry 0158 replaces 0157.
Q0033 pt 3: all neutral map-placed objects known from start; starting layouts never. Entry 0159. Q0033 done.
Q0035 pt 1: Shift nothing special for rally. Entry 0160.
Q0035 pt 2: per-building rally rules. Entry 0161.
Q0035 pt 3: feedback on unavailable command. Entry 0162. Q0035 done.
Q0036 pt 1: simultaneous last defeats = draw. Entry 0163.
Q0036 pt 2: FFA defeated -> results screen. Entry 0164.
Q0036 pt 3: defeat keeps modes (shield stays). Entry 0165. Q0036 done.
Q0043 pts 1,3,4: M3 scope confirmed; layout reading OK; feedback line OK. Entry 0166.
Q0043 pt 2: Bio Portal 150 kept; Robo Portal 400 -> 250. Entry 0167. Q0043 done.
Q0031: follow itself = Stop. Entry 0168.
Q0032: arrival radius 3 GU (both behaviours). Entry 0169. Q0046 arrived.
Q0046: drop-off destroyed mid-trip -> switch at once (detection Director's call). Entry 0170.
Q0020 pt 2: Riot Shield toggle window. Entry 0171. Q0047 arrived.
Q0020 pt 3: shield raise mid-attack deferred. Entry 0172.
Q0020 pt 4: Peacekeeper / Peacekeeper (Shielded) two unit types. Entry 0173.
Q0020 pt 5: toggle 6 frames, hotkey R placeholders. Entry 0174. Q0020 done.
Q0047 pt 1: waiting buildings in fixed internal order. Entry 0175.
Q0047 pts 2-3: no start without progress; zero-cost always passes. Entry 0176. Q0047 done.
Q0017 pt 1: shots visible over Visible tiles; attacker revealed 1.5 s placeholder, targetable. Entry 0177. Q0017 done.
Q0018 pt 1: fog delay 0.5 s replaces grace period. Entry 0178.
Q0018 pt 2: rotation 45° steps then distance. Entry 0179.
Q0018 pt 3: leash limits chasing only; PathReference rules. Entry 0180. Q0048 arrived.
Q0018 pt 4: unreachable auto-target retry (for now). Entry 0181.
Q0018 pt 5: MinRange: auto skip; explicit back off or fail if immobile. Entry 0182.
Q0018 pt 6: covered by 3 GU radius. Entry 0183. Q0018 done.
Q0048 pt 1: feedback while targeting. Entry 0184.
Q0048 pt 2: unfinished buildings own SelectionGroup. Entry 0185. Q0048 done.

## 2026-11-25 — session checkpoint
All Director questions through Q0048 answered (0106–0185). Next: GDO roster/numbers pass or loose ends.
Syndicate: Guard laser universal req Optics Lab; Agent pistol ground. Entry 0186.
Syndicate: Grenadier added. Entry 0187.
Syndicate: Assault Bike added. Entry 0188.
Syndicate: Shadebringer added (Sludge, Cover). Entry 0189. Director Q0049–Q0051 noted.
Syndicate: Shadebringer Cover duration + charges recharged in tunnels with Vault. Entry 0190.
Syndicate: units inside Cover smoke see nothing. Entry 0191.
Syndicate: Sludge affects all players' units. Entry 0192.
Syndicate: Shadebringer charges are draining tanks. Entry 0193.
Syndicate: Shadebringer not immune to own sludge, laid behind it. Entry 0194.
Syndicate: smoke blocks structures' sight; both toggles at once. Entry 0195.
Syndicate: sludge vs Mechs/Drill Units. Entry 0196. Q0053 noted.
Q0049: second Convert press cancels a deferred conversion (B). Entry 0197.
Q0049 refined + Q0053 pts 2/3: toggles set a target state; ActiveGroup only; type/group switch at press. Entry 0198 replaces 0197.
Q0050: joined group becomes active; on death next group in Tab order. Entry 0199.
Q0051: target lost from vision ends Attack/Follow, unit stops (or next queued). Entry 0200 replaces 0034 fallback.
Q0052: Set Drop-off pointer ReturnResources; load visual public, details owner-only; distinct Gather/DropOff/SetDropOff markers. Entry 0201.
Q0053 pt1: orders accepted per new type at press, executed after toggle (B). Entry 0202.
Rocketman MinRange (TBD). Entry 0203.
Q0054: A for all (dropped target ignored rest of leg; back off mid-band; cornered gives up); locked Rocketman no MinRange. Entry 0204.
Drone acceleration/drag x1.5 (top speed 8); re-measure requested for Q0055. Entry 0205.
Q0056: revealed attacker's shots drawn along whole path (B). Entry 0206.
Syndicate: Laser Battery added; Syndicate lasers red. Entry 0207.
Laser Battery: always charging; empty → same rhythm, ~63% surges. Entry 0208.
Laser Battery: Amplify dial (N^-1/3), narrow arc turret. Entry 0209.
Laser Battery req Optics Lab; LB + Artillery Rig deploy = two unit types under toggle rule. Entry 0210.
Deploy = queueable order, no undeploy until complete, type at completion (replaces 0210 toggle part). Entry 0211.
Stop while deploying winds back. Entry 0212.
Deploy not cancellable (replaces 0212). Entry 0213.
Orders during deploying held, illegal dropped. Entry 0214.
Syndicate: Subterranean Transport added. Entry 0215.
Subterranean Transport hidden underground unless detected. Entry 0216.
Subterranean Transport surfacing: tile passability, not reachability. Entry 0217.
AoE still hits hidden transport. Entry 0218.
All DrillUnits hidden underground unless detected. Entry 0219.
Transport burrow/surface = deploy model; passengers die. Entry 0220.
Transport req Forge; enters tunnels loaded. Entry 0221.
Transport passengers locked in inside network. Entry 0222.
Core principle (predictable not optimal) recorded; Q0057 A/B/A. Entry 0223.
Tunnel sides/hatches/tier look/air doors. Entry 0224.
Tunnel paths one unit at a time. Entry 0225.
Syndicate: Phantom added. Entry 0226.
Phantom turret 60-90, Guard-like role. Entry 0227.
Phantom total cone; stale fog line fixed. Entry 0228. Q0058 noted.
Q0059 placeholders; Q0060 pt1-2. Entry 0229. Q0059-Q0071 noted.
Q0058: AttackMove reach rule (path within leash+sight), no dropped-target memory; replaces 0204 pt1. Entry 0230.
Q0060 pts 3-6 + refund-what-was-paid. Entry 0231.
Correction: Tunnel upgrade refund = current top price (replaces 0231 refund). Entry 0232.
Q0061 pt1-2: Tunnel pays at ghost placement; ghosts count; refunds top price. Entry 0233.
Q0061 rest accepted. Entry 0234.
Q0073: failed chase = can't reach (A). Entry 0235.
Q0055/Q0072: measured Colonists economy = design; table/targets/saturation updated. Entry 0236.
Q0062 pt1: non-overlap across all players (B). Entry 0237.
Q0062 pt2: off-map cells count (B). Entry 0238.
Q0062 pt3a: expansions need Drillable. Entry 0239.
Q0062 pt3c/4: no buildings over expansions and vice versa. Entry 0240.
Q0062 pts 3d/5: no expansions under resources; water/mountain no tunnel space. Entry 0241.
Tunnel area fully drillable/on-map (0242); Q0074 own movement re-check B (0243).
Q0075: only shots at own objects drawn whole. Entry 0244.
Q0063 pt1: flat 2 s transit delay (placeholder). Entry 0245.
Q0063 pt7: walk in at normal speed/spacing; produced units no delay. Entry 0246.
Q0063 pt2: normal Failure rule for entering. Entry 0247.
Tunnel sides corrected (D Supplies, C back); exit nearer crystals. Entry 0248.
Q0063 rest: inside rules, regen 1%/s placeholder, upgrade old tier. Entry 0249.
Q0064: walk-out ejection; air door rate 8 frames placeholder. Entry 0250.
Q0064 pts 3,4,11; Vault/Null Chamber limits noted. Entry 0251.
Q0064 pts 5-7 rallies. Entry 0252.
Q0064 pt8 auto-eject shares queue. Entry 0253.
Q0065 expansions under construction. Entry 0254.
Q0066 Agent gathering. Entry 0255.
Q0067 Supplies gathering. Entry 0256.
Q0068 panel letters. Entry 0257.
Q0069 losing tunnels edges. Entry 0258.
Q0070 Syndicate economy check. Entry 0259.
Q0071 B: placeholders Laser Turret, Grenadier, Chemical Plant. Entry 0260.
Q0071 gap: no AoE underground unless direct target (replaces 0218). Entry 0261.
Q0071 gap reversed: AoE hits underground; expansions high armor placeholder. Entry 0262 replaces 0261.
Q0071 confirmations. Entry 0263.
Building armor rule n / n*size; placeholders corrected. Entry 0264.
Q0071 gap: passengers count against Tunnel Space. Entry 0265.
Q0071 gaps: transport passes underground structures; surfacing rules. Entry 0266.
Q0071 done: turret uses slot; detection after faction units. Entry 0267.
Syndicate: Bomber (name TBD) added. Entry 0268.
Bomber prereqs, ground only, re-arm; Vault network-wide. Entry 0269.
Bomber named Specter. Entry 0270.
Specter default return-to-rearm. Entry 0271.
Specter attack orders / ammo / queue. Entry 0272.
Specter: no T3 -> ignores attack. Entry 0273.
Satellites require Orbital Command. Entry 0274.
Satellite concept. Entry 0275.
Refract via satellites, chains. Entry 0276.
Relay (renamed from Refract) specified. Entry 0277.
Relay additive; chain break ends relay. Entry 0278.
Relay: all selected must reach; armed satellite takes Attack. Entry 0279.
Satellite thrust no recharge; armed satellite uses player vision. Entry 0280.
Satellite named Prism; shootable during launch. Entry 0281.

## 2026-11-25 session end (part)
Answered Q0069–Q0071 (0258–0267): losing-Tunnel edges, Syndicate economy check, M4 scope = placeholders (Laser Turret, Grenadier, Chemical Plant), AoE hits underground (0262; 0261 void), building armor rule n / n×size (0264), transport gaps, turret uses Tunnel slot, detection after all faction units. Syndicate roster: Specter bomber (0268–0273), Vault network-wide, Prism satellite + Laser Battery Relay (0274–0281). User's order of work: all faction units → all techs → detection. Identity check raised, awaiting answers.
2026-11-25 18:00 — Split all faction units.md/structures.md into one file per object (units/, structures/ folders with README for shared rules + index); refs rewritten; content verified line-for-line. Relayed user's request for modular code. Entry 0282.
2026-11-26 — Q0076–Q0087 arrived; answered from docs Q0078 (0283), Q0085 (0284), Q0086.1 (0285).
2026-11-26 — Q0076 discussion; asked Director for cost estimates (0286), no design change.
2026-11-26 — Q0077: eject refused during transit; no-rally 1 GU out. Entry 0288.
2026-11-26 — Q0079 as proposed. Entry 0289.
2026-11-26 — Q0080: units don't block expansions; ghosts moot; Warp In red at once. Entry 0290.
2026-11-26 — Q0081 A. Entry 0291.
2026-11-26 — Q0082 A/B/A. Entry 0292.
2026-11-26 — Q0083: friendly fire, reveal on damage, Attack Ground continuous, all shots clipped to vision (replaces 0244). Entry 0293.
2026-11-26 — Q0076/Q0088: Agent mining 4 s, keep collision, ref 3 GU, sidestep documented. Entry 0294.
2026-11-26 — Q0076 sub-points confirmed. Entry 0295.
2026-11-26 — Q0084 pts 1–3. Entry 0296.
2026-11-26 — Q0084 pts 4–6. Entry 0297.
2026-11-26 — Q0084 pts 7–9. Entry 0298.
2026-11-26 — Q0086 pts 2,4,5. Entry 0299.
2026-11-26 — Q0086 complete. Entry 0300.
2026-11-26 — Q0087 (a). Entry 0301. All open Director questions answered.
2026-11-26 — Cults Soldier → Militant. Entry 0302.
2026-11-26 — Q0089 (a): third Agent at work by 0:40; table an ideal. Entry 0303.
2026-11-26 — Gunner TailDisjointed. Entry 0304.
2026-11-26 — Acolyte → Disciple. Entry 0305. Q0092–Q0108 arrived.
2026-11-26 — Disciple cloud spell concept. Entry 0306.
2026-11-26 — Disciple cloud details. Entry 0307.
2026-11-26 — Cloud: attackers under it do full damage. Entry 0308.
2026-11-26 — Cloud modifiers/release/channel end. Entry 0309.
2026-11-26 — Cloud: damage doesn't end channel. Entry 0310.
2026-11-26 — Shared Burden named. Entry 0311.
2026-11-26 — Spell renamed Shroud. Entry 0312.
2026-11-26 — Cults buggy concept. Entry 0313.
2026-11-26 — Jackal; Chop Shop like Armory. Entry 0314. Q0109 (blocking) arrived.
2026-11-26 — Q0109 step 1: Agents wait only within reach. Entry 0315.
2026-11-26 — Cults light glider concept. Entry 0316.
2026-11-26 — Light glider details. Entry 0317.
2026-11-26 — Sparrow. Entry 0318.
2026-11-26 — Cults placeholders for all designed content. Entry 0319 (Q0092–Q0094, Q0108.1).
2026-11-26 — Q0110 (d); Recruit repair noted. Entry 0320.
2026-11-26 — Repair rules. Entry 0321.
2026-11-26 — Recruit panel letters, Assist/Repair pointers. Entry 0322 (Q0095, Q0108.2).
2026-11-26 — Sidestep 90°/body width (infantry, hover, tracked); wheeled graze. Entry 0323.
2026-11-26 — Q0111: try 0323 sidestep with 1-sq hatch first. Entry 0324.
2026-11-26 — Enter beats Repair; Agent F Repair; Mech sidestep. Entry 0325.
2026-11-26 — Agent Construct menu. Entry 0326.
2026-11-26 — Q0096 Basic/Advanced. Entry 0327.
2026-11-26 — Q0096 Basic/Advanced (0327); placeholder+cleanup batch (0328: Q0123, Q0125, Q0112.1, Q0120.1, Q0124.5-6).
2026-11-26 — Q0124.1-4: repair ends; gliders no; expansions regen. Entry 0329.
2026-11-26 — Q0114.1/.3, Q0121.2, regen in combat. Entry 0330.
2026-11-26 — MaxHP up keeps damage. Entry 0331.
2026-11-26 — First in first trained; keep damage. Entry 0332.
2026-11-26 — Gunner firing 4 frames. Entry 0333.
2026-11-26 — Shroud rules, Disciple ungroupable. Entry 0334.
2026-11-26 — Garrison, entrances, Temple, prereqs, Shrine. Entry 0335.
2026-11-26 — Retroactive augment research; Shrine sides; Q0127 accept. Entry 0336.
2026-11-26 — Kinds, Release, Eject All; Q0128.1. Entry 0337.
2026-11-26 — All Cults upgrades retroactive; DrillUnit sidestep. Entry 0338.
2026-11-26 — Q0097 group construction. Entry 0339.
2026-11-26 — Q0098 refunds. Entry 0340.
2026-11-26 — Q0099 Recruitment Area. Entry 0341.
2026-11-26 — Q0100 Hall production. Entry 0342.
2026-11-26 — Q0129 sidestep side. Entry 0343.
2026-11-26 — Q0101.1. Entry 0344.
2026-11-26 — Q0102. Entry 0345.
2026-11-26 — Q0103 economy check. Entry 0346.
2026-11-26 — Q0104 entering pool buildings. Entry 0347.
2026-11-26 — Q0105.3-5. Entry 0348.
2026-11-26 — Q0106 evacuation. Entry 0349.
2026-11-26 — Q0107 (b). Entry 0350.
2026-11-26 — Preview shows own pending Halls. Entry 0351.
2026-11-26 — Preview counts remembered Halls. Entry 0352.
2026-11-26 — Q0119. Entry 0353.
2026-11-26 — Q0120 Sparrow flight. Entry 0354.
2026-11-26 — Sparrow grip 0.5. Entry 0355.
2026-11-26 — Q0122: Rocketman/Arsenal placeholders. Entry 0356.
2026-11-26 — Q0090. Entry 0357.
2026-11-27 — Q0091 pop-up turret details. Entry 0358.
2026-11-27 — Turrets Tunnel-only; Agent panel reverted. Entry 0359.
2026-11-27 — Turrets neutral with Tunnel. Entry 0360.
2026-11-27 — Missile platform concept. Entry 0361.
2026-11-27 — Q0130 (d). Entry 0362.
2026-11-27 — Hand of Heaven. Entry 0363.
2026-11-27 — Prayer-mobile; Jackal→Seeker. Entry 0364.
2026-11-27 — Prayer-mobile placeholders. Entry 0365.
2026-11-27 — GDO placeholder pass. Entry 0366.
2026-11-27 — Syndicate placeholder pass. Entry 0367.
2026-11-27 — GDO rule confirmations. Entry 0368.
2026-11-27 — Syndicate rule confirmations. Entry 0369.
2026-11-27 — Session end: all Director questions answered through Q0130; GDO/Syndicate placeholder passes; Cults roster: Hand of Heaven, Prayer-mobile, Seeker rename; turrets Tunnel-only and neutral with Tunnel; Cults identity check given (tensions in insights).
2026-11-27 — Doc reorg (user request): split selection_and_hud, behaviors, syndicate/tunnels; moved Cults Recruitment Hall and Storage to structures/ (restoring the lost RecruitmentHall heading). Content verified line-for-line; refs and index updated. Entry 0370.
2026-11-27 — Q0131–Q0142 arrived; Q0132/Q0138/Q0141 answered from docs (0371).
2026-11-27 — Q0131 (a). Entry 0372.
2026-11-27 — Q0133 (a). Entry 0373.
2026-11-27 — Q0134 (a) + guideline. Entry 0374.
2026-11-27 — Q0136: drop-off nearest the worker at end of mining, tie earlier id. Entry 0375.
2026-11-27 — Q0137 (a), Stop clears the lock. Entry 0376.
2026-11-27 — Q0139 (b). Entry 0377.
2026-11-27 — Q0140 (b). Entry 0378.
2026-11-27 — Q0142 (b). Entry 0379.
2026-11-27 — Q0135 partial: Storage back to 3x2. Entry 0380.
2026-11-27 — Q0135 answered: realistic opening should overtake by ~4:00; longer timeline to 6:00. Entry 0381.
2026-11-27 — Economy comparison metrics (income/s, mined, bank, spent on economy). Entry 0382.
2026-11-27 — Economy runs: all spending is economy, Generators included. Entry 0383.
2026-11-27 — Agents re-pick Tunnel every return. Entry 0384.
2026-11-27 — Q0144 (part): rerun with two-sided 8-patch line (~32 seats), One vs Two Halls, start with 1 Storage, Storages as needed. Entry 0385.
2026-11-27 — Q0143 (a). Entry 0386.
2026-11-27 — Hall placeable at map edge, off-map tiles non-Recruitable (replaces Q0099). Entry 0387. Q0145 arrived.
2026-11-27 — DC Place button with progress bar. Entry 0388.
2026-11-27 — Recruit E: Attack. Entry 0389.
2026-11-27 — Ghost entrance/exit arrows. Entry 0390.
2026-11-27 — Faster augmentations (3 s / 6 s). Entry 0391.
2026-11-27 — EF/DS Place progress (0392); Q0145 (a) (0393); arrows on selected (0394); Hall groupable (0395); rally on unfinished (0396).
2026-11-27 — Attack always A; Attack issued to all (non-attackers move/follow). Entry 0397.
2026-11-27 — Worker panels W build / A attack; unarmed hide A, Attack = Move. Entry 0398.
2026-11-27 — A shown if any selected group can attack. Entry 0399.
2026-11-27 — Right-click in menus doesn't reset; in targeting goes to DefaultState. Entry 0400. Q0146/Q0147 arrived.
2026-11-27 — Q0146 (a): Economy check closed. Entry 0401.
2026-11-27 — Q0147: computer players playtest tool, fair knowledge. Entry 0402. Q0148 arrived.
2026-11-27 — Q0148 part 1: Sparrow sight 8; Attack Move unchanged. Entry 0403.
2026-11-27 — Q0148 part 2: glider Move completes on arrival. Entry 0404.
2026-11-27 — Q0148 part 3: gliders separate slowly; radii 48/48/64. Entry 0405.

## 2026-11-26 — Q0149–Q0152 arrive
- Q0150 answered from the docs (0396 wins): Colonists Warp In doc now allows a rally point on portals warping in (0406).
- Q0151 part 3 answered from the docs (0399, "whichever group is in focus"): 0407, no doc change.
- Q0149, Q0151 parts 1–2, Q0152 brought to the user.
- Q0149 answered (user: c): a glider's pass ends when the target's centre is out of range; loop no longer grows with target size (0408).
- Q0151 part 1 (user: a): shielded Peacekeepers follow an explicit Attack's target; peacekeeper.md updated (0409).
- User: Shift-/Ctrl-/double-click now work on own buildings too (0410).
- Q0151 part 2 (user: a): box still selects one building; Halls are multi-selected by modifier clicks (0411). Q0151 closed.
- Q0152 (user): glider push a third of HoverCraft strength, spreading ~10 s+ (0412). All questions through Q0152 answered.
- Playtest: full screen by default (F11/Alt+Enter toggle), cursor confined while focused, 8 px pan margin (0413).
- Playtest: temporary menu on F10 and at game end, Restart / Quit / Resume, pauses (0414). Q0153 arrived.
- Minimap designed (0415), user asks to prioritise it.
- Map starts explored by default (neutral objects remembered, no player objects), command-line flag (0416).
- Q0153 parts 1, 3: tread-based turning law, TrackWidth replaces SpeedToTurnRadiusRatio, ReverseMaxSpeed half (0417).
- Q0153 part 2 (user: b): crushers crush while spinning in place (0418).
- Q0153 part 4 (user: b): surfaced Transport crushes (0419). Q0153 closed.
- Q0154 answered from docs + placeholder permission: DragMovement numbers for Hornet, Phantom, Prism, drone (0420).
- Q0155 (user: 3b, 4a; rest designer placeholders): Drone Operator details (0421).
- Q0156 (user: b): Radar Station Ungroupable (0422).
- Q0157 (user: b): low Power slows cooldowns, turret fire, rearming (0423).
- Q0158 (user: 1a, 2a): services parallel; eject stays inside-longest (0424).
- Q0159 (user: 1b, 2a, 3a): Shadebringer trail rules (0425).
- Q0160 (user): mines are deployed units, selectable; hover passes over; no blast when destroyed; buying queues (0426).
- Q0161 (user: a): Outpost keeps the Prospector's damage (0427).
- Q0162 (user): Airfield landing/take-off rules, aircraft destroyed with Airfield, Sparrow appears on runway (0428).
- Q0163 (user): Field Engineer builds inside alone like an Agent, comes out on completion, 75% cancel refund, Ungroupable (0429).
- Q0164 (user: 1b, 2a, 3a): Bunker drops shield; Tent heals only units on map, only once complete (0430).
- Q0165 answered from docs + placeholder: Phantom 16 f descend/rise, air target (0431).
- Q0166 (user: 1a, 2a, 3c): Transport rules (0432).
- Q0167 (user: 1a, 2a): smoke reveals attackers; blocks Scan inside (0433).
- Q0168 answered from docs + placeholders: Prism panel, Thrust queueable, orders held during launch (0434).
- Q0169 (user): GDO Supply costs on 6 units; Chopper Tower repair at repairers' rate (0435).
- GDO starting Supplies 1 (0436).
- Q0170 (user: 1): Sparrow takeoff run always finishes (0437).
- Q0171 answered from docs: Shift-queued orders wait behind lock/channel (0438).
- Q0172 part 2 answered from docs: group Reverse uses magic box (0439).
- Q0172 part 1 (user: a): idle tracked/drill vehicles stand, hover yields (0440). All questions through Q0172 answered.
- Supply costs: Drone Operator 1, Twister 1 (0441).
- Supply Chopper unit transport designed (0442): lands to load/unload instantly, takes off itself, passengers die with it.
- Minimap alerts: off-screen damage ping, throttle, Space jumps to latest (0443).
- Session pause (2026-11-26): all Director questions through Q0172 answered (0406–0443). User away to think about unit designs.
- Q0174 answered from docs + placeholder: Chop Shop keys W HoH, E Prayer-mobile (0444). Q0173 to user.
- Q0173 (user): keep aiming; Rocketman missiles AoE (normal + locked), domain of target, Damage 40 / radius 32 (0445).
- Q0175 (user: 4): default rally point 3 GU out for vehicle buildings (0446).
- 0447: correction, default rally can be cleared by rallying on the building.
- Session pause (2026-11-26, later): Q0173–Q0175 answered (0444–0447). User away to think about unit designs.

## 2026-11-27 — Disciple: Mirage; Shroud lingers
- User designed Mirage (instant, 4 illusions N/E/S/W, ×2 damage, indistinguishable to enemies, owner sees "(illusion)", no Unit Control, controllable, have sight, Shroud animation mirrored without cloud, can garrison and fire for real; end on death/parent death/recast; casting Mirage cancels Shroud). Shroud cloud lingers 1.5 s after the channel ends.
- Designer placeholders: 50 energy, 1 GU offset, hotkey F (W is Reverse slot).
- Files: factions/cults/units/disciple.md, structures/garrison.md, README.md, units/README.md. Change entry 0448.
- Q0176–Q0184 recorded (non-blocking), not yet presented.
- Q0176 answered from docs (0449): combat.md stale rows fixed.
- User: Disciples and illusions don't fire from a Garrison (they can still enter, sheltered) — 0450 (replaces part of 0448). Q0177: option 3, vehicles park around a taken rally point — 0451. Exit-blocked warning wanted; notifications pinned (new loose end).
- Q0185: illusions show parent's live energy (0452).
- Q0178: braking crushers crush (1b), crush gives no alert (2a) — 0453.
- Q0179: back-off to MinRange+1 GU for all units; can't-aim → reposition (explicit) / leash (auto); step 4 hull-aim from docs — 0454.
- Q0180: Metabolism ±15%/increment additive (attack + movement), Inspire ×1.25 multiplicative (both), new combat.md > AttackSpeed frame rule — 0455.
- Q0181: air SeparationRadius = side + 8 su placeholders (0456).
- Q0182 parts 1–3: Chopper UC 2, Outpost Groupable true, mine sight 1 GU armour 12/12 (user) — 0457. Part 4 (Hornet missile) pending user.
- Q0182 part 4: Hornet missile AoE ground-only, 45 over 32 su (0458).
- Q0183: ejected vehicles without orders drive 3 GU out of the Tunnel exit and park around the point (0459).
- Q0184: Bike MinRange 1 GU; Attack Ground repositions / MinRange back-off (0460).
- Q0186: mixed selection: units that can't hit follow with group; alone: invalid target (0461).
- 2026-11-27: Pilgrim (Cults paratrooper glider) designed with user; name chosen over Ark (Ark kept for airship). Cost 2 Recruits (user). 0462.
- Q0187: Null Chamber sight bonus vision-only (behaviour unchanged by buffs); finished turn always buffs (0463).
- Q0188: illusions copy parent's timed buffs (remaining time); Shift+F queues Mirage as a step (0464).
- Q0189: landed aircraft hold fire; queued orders wait for full rearm; Return to Base renamed Rearm (user); slots 2x2; no slot → wait inside; Hornet example shares corrected (0465).
- Q0189 part 2 revised: Return to Base name kept; queued orders run on landing (0466). Q0190: scans from centre; Shadebringer full tanks; new Tech Gates sub-mechanic (0467).
- Shadebringer: one shared tank 200, 10/s per toggle, refill 10/s (user: related, tension); Tech gate mark on full tanks removed (0468).
- Q0191: transport unload: crowded stay aboard, pips owner-only, F stops first (0469).
- Q0192: no launch cone, must face target; limited-ammo aircraft no turret (Specter turret removed); Aim 2 for Dragonfly/Hornet/Specter; landing approach as built (0470).
- Q0193: option (a) mechanics docs, independent archetypes (user). First: systems/mechanics/carrying.md; Transport/Chopper/Pilgrim refer to it (0471).
- Q0193 migration: systems/mechanics/modes.md (Deploy, Toggle) (0472).
- Q0193 migration: systems/mechanics/aircraft_landing.md (Vertical/Runway/Field; Assigned/Network base) (0473). Flag: destroyed-with-structure now general (Pilgrim on Airstrip) — to confirm.
- Q0193 migration: systems/mechanics/garrisoning.md (0475). Flag: Bunker evacuation 'around' vs Garrison 'inside' footprint.
- Q0193 migration: systems/mechanics/hp_restoration.md (0476).
- Bunker evacuation inside former footprint (user) (0477).
- Q0193 migration: systems/mechanics/energy_and_effects.md (0478).
- Q0193 migration: systems/mechanics/production.md (0479).
- Q0193 migration: systems/mechanics/construction.md (0480).
- Q0193 migration: systems/mechanics/spawned_objects.md (0481).
- Q0193 migration: systems/mechanics/gathering.md (0482). Open: Recruit job rules.
- Q0193 migration: drain toggle + ground fields in energy_and_effects (0483).
- Design audit/migration complete (0471–0483). Single-unit mechanics stay in unit docs.
- Recruits follow gathering job rules (user) (0484).
- Bastion designed (user: Garrison on treads; name Bastion), Garrison vehicle archetype defined (0485).
- Bastion requires Machine Shop (user) (0486).
- Purifier (Syndicate heavy infantry, Hideout, Forge, flamethrower) started; user thinking about the attack (friendly fire). Not in docs yet.
- Q0194: empty worker right-click: own rules decide (repair default on damaged own building) (0487).
- Q0195: automatic return drops queued orders (0488). Q0194 confirmed by user.

## Session end (2026-11-28)
Done this session: Mirage + Shroud linger; Garrison no-fire for Disciples; rally parking; Metabolism/Inspire %; mines; Hornet AoE; Bike MinRange; reposition-to-aim; Pilgrim; Bastion (+ Machine Shop); Shadebringer single tank; Tech Gates; mechanics migration (systems/mechanics/, 10 docs, 0471–0483); Q0176–Q0195 answered (0449–0488). Purifier shelved. Next: Colonists units.
- Q0196–Q0203 received; Q0199 answered from docs (0489).
- Q0196/Q0197: acquisition reach = max(unbuffed sight − 1 GU from centre, weapon range) (0490).
- Acquisition reach as one radius (0491); Q0198 Prism thrusts claim charges (0492).
- Q0200: burst unstoppable; thrust at own position refused (0493).
- Q0201: Laser Battery aims each surge inside 16 f cycle (Aim 2), starts full (0494).
- Q0202: landed aircraft block ground units (0495). Q0204, Q0205 received.
- Q0203: Enter interrupts a busy Landing carrier (0496).
- Q0204: acquisition reach: base sight, effective range, elevation per part (0497).
- Q0205: relay centre-to-centre, nearest leading Prism (0498).
- Q0207: idle units respond to attack (0499).
- Q0206: docked carrier Enter only docked; falling orders held (0500).
- Q0208–Q0221 received; Q0213 answered from docs (0501).
- Q0218 intended (Specter for buildings/clumps); Prism never descends, corrects 0501 (0502).
- Q0210: Lay Mine by magic box; centre trigger; hard to clear (0503).
- Q0208: stock purchases like production queue, V cancel (0504).
- Q0211: deploy footprint blocks during switch (0505). Q0222 received.
- Q0212 smoke laid clear/edge by tiles (0506); Q0223 V cancel on Drone Operator (0507).
- Q0222: deploy starts after full stop (0508).
- Q0215: Prospector group deploy by Drones' rule (0509). Q0224 received.
- Q0216: unarmed Specter Attack Ground re-arms; ejected with no Vault stays out (0510).
- Q0217: burrowed Enter surfaces at first spot on the way (0511).
- Q0219: expansions allowed under surfacing spot (0512). Q0225 received.
- Q0225: refused when given (0513).
- Q0225 reversed by user: taken then dropped (0514, voids 0513).
- Q0221: Inspire attack speed for all infantry incl. borrowed attacks (0515).
- Q0209: Relay keys C/V, End Relay, own pointer (0516). Augmentations on borrowed attack: kept (user).
- Q0214: mine fuse bar, see-through smoke haze, Lay Mine point / Outpost ghost (0517).
- Q0220: looks: owner-only bomb marker, burrow bars/outline, ammo pips incl. selection squares (0518).
- Q0226: no glider exception to target-lost rule (0519).
- Q0224: discovery by sight only (0520).
- Q0224 reconsidered; a kept, rationale added to PathKnowledge.
- Multi-hit attacks defined (0521). Colonists units started: Lancer next.
- Attack upgrades and armor apply per damage instance (0522).
- Q0227 label Cancel; Lancer attack basics (0523).
- Lancer complete (0524).
- Lancer renamed Slinger (0525).
- Skylance renamed Skysling (0526).
- Q0228: smoke shown where it would be seen but for smoke (0527).
- Skysling: air only, 5-missile salvo (0528).
- Plasma Turret: FullyConnected streak, ground, single target, mid rhythm (0529).
- Specter Return to Base: nearest T3 Tunnel, no assignment (0530).
- 2026-12-01: Lancer (Colonists hover light vehicle, rival of Raptor/Assault Bike/Seeker): user chose a beam with more damage up close (vs ramping), a very narrow turret arc, ground only, and the name "Lancer" (freed by the Slinger rename). New shared rule systems/combat.md > Damage by distance (linear MaxDamage→MinDamage over base Range, gap at delivery). New lancer.md; Heavy Portal Produces; indexes; name notes in slinger/skysling (0531). Q0229 received (non-blocking), recorded.
- 2026-12-01: Q0229 answered (0532): multi-hit ammo/charge per cycle (reverses as-built per delivery), burst round the attacker keeps blasting, lead-in 1 frame.
- 2026-12-03: Scout renamed Wisp (user): flying invisible drone-like detector (0533). Stealth form and detection mechanic under discussion.
- 2026-12-03: Wisp renamed Observer (user) (0534).
- 2026-12-03: Stealth & detection mechanic (hidden = invisible incl. underground; detection reveals hidden enemies within DetectionRadius); Observer: always invisible, detection slightly < sight, placeholders (0535). Other factions' detectors deferred.
- 2026-12-03: Transporter (user-designed): Robo Portal HoverCraft, Relay Array, no capacity, energy; Transport teleports any own unit to itself at 25 × BeaconCapacityCost, short delay, target frozen, Transporter free; arrival where it is at completion. New Targeted unit cast archetype (0536).
- 2026-12-03: Transporter leapfrogging (transporting each other) confirmed acceptable (note in transporter.md; no behaviour change).
- 2026-12-03: Transport made Shift-queueable (user), paid when its turn comes; Queueing rule extended to targeted unit casts (0537).
- 2026-12-06: Shield Battery (user-designed): tracked, no attack, Heavy Portal, Fusion Core + Structural Analyzer; energy; Overcharge (+max and current, clamp at end), Regeneration Field (drain toggle), Stasis Shield (own/enemy, targetable but no damage, frozen in time, no early release, Transport refused) (0538).
- 2026-12-06: Stasis Shield units only; no stasis on a unit already in stasis (0539).
- 2026-12-06: Lancer's beam upgraded by Fusion Core energy weapon upgrades (0540).
- 2026-12-06: Slinger redone (0541): missiles air only; converts to Rifle Slinger (Rifle Legionnaire's rifle) like the Legionnaire; Missile Slinger produced; per-weapon reloads keep running across switches. Star Portal glider started (all-rounder), paused.
- 2026-12-06: Form names → Legionnaire (Sabre/Rifle), Slinger (Missile/Rifle); files renamed (0542).
- 2026-12-06: Talon (user-named): Star Portal Glider, all-rounder, instant plasma bolts, ±30° turret, wide turn radius, unlimited ammo; placeholders (0543).
- 2026-12-06: Talon concept recorded: hybrid space/atmosphere fighter, slower than the Dragonfly, less manoeuvrable than the Sparrow (rationale only; placeholders already match).
- 2026-12-06: Multi-hit attacks and Damage by distance moved to systems/mechanics/ (user: mechanics in separate files); new Multiple Weapons mechanic (0544).
- 2026-12-06: Warden (user-named): Heavy Portal hover, Exophysics Engine, missile salvo vs air + slow AoE non-homing torpedo vs ground (Attack Ground), 360° slow turret, slow turning/high accel/high drag; Exophysics upgrades both (0545).
- 2026-12-06: Damage Ramp mechanic (time-held, instant reset) for the coming treaded beam vehicle (0546).
- 2026-12-07: Demolisher (user-named): Heavy Portal treaded, Structural Analyzer only, narrow turret, damage-ramp energy beam (Laser Battery look), semi-siege: outranges all static ground defenses (range 8 vs max 7 incl. high ground; Rocketmen can't lock in a Bunker) (0547).

## 2026-12-07 — Q0230 answered (0548)
- New Director questions Q0230–Q0234 recorded; user: go one by one.
- Q0230: placeholder stats/cost/WarpInTime/panel for all six Colonists tech buildings (incl. Navigation Spire, Psionic Amplifier). Constructs List filled. Refined-resource costs deferred to the numbers pass (user).
- Files: structures/{exophysics_engine,fusion_core,relay_array,navigation_spire,psionic_amplifier,structural_analyzer}.md, economy.md. Change entry 0548.

## 2026-12-07 — Q0231 answered (0549)
- User: portal upgrade option a (production stops; empty queue required; stays lower stage until done; cancel = full refund).
- Designer: V key, paid when ordered, HP/Shields keep damage, multi-select as group production; placeholders for upgrade cost/time and Heavy/Star Portal stats (3x3 footprint kept, AABB), panels.
- Files: structures/README.md, bio_portal.md, heavy_portal.md, star_portal.md. Change entry 0549.

## 2026-12-07 — Q0232 answered (0550)
- User: Lancer stops at Range like every unit (for now); may adjust approach behaviour for all vehicles later (loose end added).
- Files: units/lancer.md, systems/mechanics/damage_by_distance.md. Change entry 0550.

## 2026-12-07 — Q0233 answered (0551)
- User: Damage Ramp resets when the target leaves the turret's arc (flanking counterplay).
- Files: systems/mechanics/damage_ramp.md, units/demolisher.md. Change entry 0551.

## 2026-12-07 — Q0234 answered (0552)
- User: all six Stasis/Transport edge-case readings confirmed.
- Files: units/shield_battery.md, units/transporter.md, units/weapon_conversion.md, systems/units.md. Change entry 0552.

## 2026-12-07 — Invisible units show as a refraction (0553)
- User: undetected invisible units appear to enemies as a refraction/blur, like StarCraft cloaking. Readings: always (moving or still) in vision; not selectable/targetable; not on minimap; underground objects show nothing.
- Files: systems/mechanics/stealth_and_detection.md, units/observer.md. Change entry 0553.

## 2026-12-07 — Q0236 answered from the docs (0554); Q0235 recorded
- Q0236: an Attack on the same target keeps the ramp (attack doesn't leave its target); reset-list wording clarified.
- Q0235 (targeted cast vs caster's orders) recorded for the user.
- Files: systems/mechanics/damage_ramp.md. Change entry 0554.

## 2026-12-07 — Q0238 answered (0555); Q0239, Q0240 recorded
- User: Overcharge kept through weapon switches, lost when a Drone becomes a Beacon (a building).
- Files: units/shield_battery.md. Change entry 0555.

## 2026-12-07 — Q0237 answered (0556)
- User: minimap pick = nearest valid unit whose mark the click touches; otherwise invalid-target feedback.
- Files: systems/controls/hud.md, units/transporter.md. Change entry 0556.

## 2026-12-07 — Q0239 answered (0557)
- User: the Lancer's momentum slide past Range is intended for now; review vehicle approach after all units and tech.
- Files: units/lancer.md. Change entry 0557.

## 2026-12-07 — Q0240 answered (0558)
- User: energy regenerates while a drain toggle is on (net = regen − drain); Shield Battery field lasts 160 s from full.
- Files: systems/mechanics/energy_and_effects.md, units/shield_battery.md. Change entry 0558.

## 2026-12-07 — Q0235 answered (0559)
- User: targeted casts work like a turret: in range (or no range) cast at once and keep orders; out of range the cast is an order (approach, cast, stand); a newer cast overrides an earlier pending cast order, so the caster stops.
- Files: systems/mechanics/energy_and_effects.md, units/shield_battery.md, units/transporter.md. Change entry 0559.

## 2026-12-07 — Cast source / aimed Suppress (0560)
- User: a caster's cast source is a turret with its own arc (not necessarily 360°). CastArc default 360° (Shield Battery, Transporter); Prayer-mobile 90°; Suppress becomes a Targeted direction cast (click a point; within arc cast at once and keep orders; outside, turn then cast then stand). Direction-only click, instant aim within the arc.
- Files: systems/mechanics/energy_and_effects.md, cults/units/prayer_mobile.md, colonists/units/shield_battery.md, colonists/units/transporter.md. Change entry 0560.

## 2026-12-07 — Q0241 answered (0561)
- User: stasis breaks a channel (Shroud ends; cloud lingers 1.5 s; nothing resumes).
- Files: units/shield_battery.md, systems/mechanics/energy_and_effects.md, cults/units/disciple.md. Change entry 0561.

## 2026-12-07 — Q0242 answered (0562); Q0243 recorded
- User: nothing can affect a unit in stasis (no heal/repair; reading: no new buffs/debuffs).
- Files: units/shield_battery.md, systems/mechanics/hp_restoration.md. Change entry 0562.

## 2026-12-07 — Q0243 answered (0563)
- User: target Prism in stasis cancels the relay; a link in stasis reroutes via an alternative path, else cancels.
- Files: syndicate/units/laser_battery.md, colonists/units/shield_battery.md. Change entry 0563.

## 2026-12-07 — Relay reroutes on any chain break (0564)
- User: rerouting applies to destroyed links and links out of range too.
- Files: syndicate/units/laser_battery.md. Change entry 0564.

## 2026-12-09 — Q0244 answered (0565)
- User: Demolisher Range stays 8; uphill vs high-ground turret is an even 7 v 7 for now; revisit in numbers pass.
- Files: units/demolisher.md. Change entry 0565.

## 2026-12-11 — Psion (0566, 0567)
- Stasis rules moved to systems/mechanics/stasis.md (no rule change; cooldowns pause; effects on others continue) (0566).
- User designed the Colonists psionic infantry, the Psion (tentative name): heavy infantry, anti-vehicle disruptor; Disable (tether on ground vehicles, fixed duration + leash), Phase Anchor → Phase Shift (two-stage blink, projectile over everything, fizzles), Preserve (self-stasis, Disable holds); all cooldowns, no energy; attack TBD. New mechanics: ability_cooldowns, disable, anchored_teleport (0567).
- Files: psion.md, 4 mechanics files, bio_portal, psionic_amplifier, structures/README, units/README, design/README, shield_battery and pointer updates.

## 2026-12-12 — Psion melee attack (0568)
User: the Psion gets a strong melee attack, slower than the Sabre but more damage, relatively low cooldown. Written: psion.md (AttackAttributes, placeholders 30 dmg / 16 frames, full BasicCombatUnitInterfaceState), fusion_core.md (Psion melee under energy weapon upgrades, designer reading), READMEs. Change entry 0568.

## 2026-12-12 — Game flow and menus (0569)
User designed the front end: main menu (Custom Game, Map Editor, Load Replay, Exit); everything returns to the main menu. Custom Game: P1 human, P2 computer, faction dropdowns incl. Random, computer profile dropdown, maps with 2+ start positions, random start positions. Replays always saved (also on quit), named by date/time; viewer with P1/P2/full vision, ½–4× speeds, clickable progress bar, hide toggle. New core/game_flow.md; game_rules.md (Quit → main menu, menu-chosen computer players, Restart keeps rolls); map_editor.md; README. Change entry 0569.

## 2026-12-12 — Replay start vision (0570)
User: replays start in full vision; viewer hotkeys, replay management and anything other than 1v1 vs AI later. game_flow.md updated; change entry 0570.

## 2026-12-12 — Q0245: Disable pauses a process under way (0571)
User: option 1. disable.md Rules updated. Change entry 0571.

## 2026-12-12 — Q0246: a disabled vehicle can't be pushed (0572)
User: option 1 (held, like stasis). disable.md Rules updated. Change entry 0572.

## 2026-12-12 — Q0247: Phase Anchor edge cases; Preserve cooldown 33 s (0573)
User: (a) both parts. anchored_teleport.md (caster dies → projectile vanishes; Transported → Phase Shift after arrival, not during the delay); ability_cooldowns.md (no self-stasis exception). Change entry 0573.

## 2026-12-12 — Q0248: Map Editor opens on a new default map (0574)
User: option 1. game_flow.md > Map Editor. Change entry 0574.

## 2026-12-12 — Q0249: leaving is a defeat; player names (0575)
User: leaving = defeat for the leaver in general; names "Player 1" / "Player 2 (computer "rush")". game_rules.md (End of Game), game_flow.md. Change entry 0575. All Director questions answered (through Q0249).

## 2026-12-12 — Shield Battery passive Regeneration Field (0576)
User: Regeneration Field passive (always on, free), +2 shields/s (instead of ×3); briefly ground units only, then "all units is fine" → own units ground and air, buildings excluded (wording; flagged). shield_battery.md, combat.md, energy_and_effects.md, stasis.md, READMEs. Change entry 0576. Recorded Q0250, Q0251.

## 2026-12-12 — Regeneration Field includes buildings (0577)
User: units and buildings. shield_battery.md, combat.md, READMEs. Change entry 0577.

## 2026-12-12 — Regeneration Field off while disabled / in stasis (0578)
User: option a. shield_battery.md; general "passive auras stop" rule in disable.md and stasis.md. Change entry 0578.

## 2026-12-12 — Q0250: a leaver's buildings become neutral (0579)
User: option a. game_rules.md > End of Game. Change entry 0579.

## 2026-12-12 — Q0251: surfacing counts as on the surface (0580)
User asked whether a surfacing DrillUnit reserves its spot (yes, already): that made the "underground until complete" reading an invisible obstacle, so user chose option 2: visible and targetable from the start of surfacing; mode changes at completion. subterranean_transport.md, units.md, combat.md, disable.md, stealth_and_detection.md. Change entry 0580. All Director questions answered (through Q0251).

## 2026-12-12 — Psion abilities Shift-queueable (0581, Q0252 in part)
User asked why the Psion's abilities weren't queueable: it was a designer reading (blink) and default silence (Disable, Preserve). User: all queueable; Phase Shift only once the anchor has actually launched; a queued Preserve drops orders behind it. anchored_teleport.md, disable.md, psion.md, ability_cooldowns.md, energy_and_effects.md. Change entry 0581. Q0252's general rule still open.

## 2026-12-12 — Preserve always clears orders (0582)
User: (a) immediate Preserve also clears orders. psion.md, stasis.md exception. Change entry 0582.

## 2026-12-12 — Every ability queueable by default (0583, Q0252 done)
User: (a). energy_and_effects.md > Queueing rewritten: every unit ability queueable unless its doc says otherwise; mode switches, drain toggles and Amplify are not; Shift on those uses them at once. Change entry 0583. All Director questions answered (through Q0252).

## 2026-12-12 — Q0253: stasis drops orders, with feedback (0584)
User: (b) feedback, reframed as orders dropped because the unit is in stasis; then (a) applies to every stasis. stasis.md Orders rule replaced (orders dropped with feedback once, orders during stasis refused, idle after; modes and processes kept); psion.md Preserve simplified; disable.md note. Change entry 0584.

## 2026-12-12 — Shield Regeneration Aura mechanic; Battery ground-only (0585); carrier in design
User started the Colonists carrier (Talon support; rally-into-carrier; capacity 6; repair + Overcharge inside, timer from launch; Launch Talons; air aura). Aura extracted to systems/mechanics/shield_regeneration_aura.md; no stacking; Shield Battery now own ground units and buildings only. Change entry 0585. Carrier decisions recorded in insights, not yet in docs.

## 2026-12-12 — Colonists Carrier (0586)
User designed the Carrier: unarmed hovering Talon support from the Star Portal (Navigation Spire); 6 Talons; portal rally into it; repair and charging one at a time in parallel (priorities by entry / full HP); Overcharge appears on exit; Launch Talons (all, stream; attack/attack-move); air shield aura; Talons survive its destruction. New: carrier.md, carrying.md Hangar carrier, interface.md Rally points on a container. Star Portal, Navigation Spire, READMEs, Shield Battery Overcharge note. Change entry 0586.

## 2026-12-12 — Carrier rally is a portal rule (0587)
User: the container-rally generalisation was wrong; it holds for Tunnels and the Star Portal only because of how each works. Removed interface.md rule; carrier.md states the portal rationale. Change entry 0587.

## 2026-12-13 — Rosters complete; four units pinned (0588)
User: rosters complete for now; pinned GDO flying caster, Syndicate AA, Cults airship bomber, Colonists psionic flying caster. Roster status sections in all four units READMEs; Psionic Amplifier, Star Portal, Airstrip notes. Change entry 0588. Recorded Q0254.

## 2026-12-13 — Q0254: Launch Talons mid-stream (0589)
User: 1a, 2a. carrier.md Launch Talons. Change entry 0589.

## 2026-12-13 — Rally on enemy unit resets; lost-target launch stops (0590)
User proposed resetting rally points on enemy units that die/leave sight; agreed with designer's suggestion to keep enemy-structure rallies and to stop the launch (rest stay aboard). interface.md rally rule rewritten; carrier.md. Change entry 0590 (revises 0589 part 2).

## 2026-12-13 — New detectors (0591)
User: GDO Missile Turret and Scan, Colonists Skysling, Syndicate Prism are detectors. Placeholders: radii 6/6/5, Scan = its circle. Docs updated. Change entry 0591. Cults: none yet; Null Chamber radius TBD.

## 2026-12-13 — Cults detectors (0592)
User: Garrison and Bastion are detectors, always (a). Placeholder radius 5. Change entry 0592.

## 2026-12-13 — Null Chamber detection (0593); detection pass done
User accepted placeholders: radius 4, lasts the whole buff. null_chamber.md, stealth_and_detection.md. Change entry 0593.

## 2026-12-13 — GDO Arsenal research (0594)
- User: weapon upgrades by weapon type (Missile Weapons, Barrel Weapons), Field Armor for infantry; mines/drones not upgraded; level 2 needs a Supply Tower, level 3 needs Propulsion Labs / Advanced Mechanics / Career Campus. GDO research Supplies guidance, not a rule (L1 SC only; L2–3 and one-offs add Supplies).
- Designer placeholders: costs, times, per-level bonuses, panel.
- Files: gdo/structures/arsenal.md, gdo/overview.md, 10 GDO unit/structure docs (pointers), READMEs. Change 0594. Recorded Q0255, Q0256 as open.

## 2026-12-13 — Shield Training (0595)
- User: Career Campus one-off "Shield Training" enables the Peacekeeper's Riot Shield (tech gate); may later become a damage-reduction buff. Supplies rule reworded as guidance. Armour lines approved in principle, names pending.
- Files: gdo/structures/career_campus.md, gdo/units/peacekeeper.md, READMEs. Change 0595.

## 2026-12-13 — Mechanical Expertise (0596)
- User: Career Campus "Mechanical Expertise": Field Engineer builds and repairs faster; repair spend per second unchanged (so cheaper per HP; option a). Rocketman gets nothing at the Career Campus.
- Files: gdo/structures/career_campus.md, gdo/units/field_engineer.md, systems/mechanics/hp_restoration.md, READMEs. Change 0596.

## 2026-12-13 — Mechanical Expertise: mines and drones (0597)
- User: Mechanical Expertise also speeds up Twister Buy Mine and Drone Operator Build Drone. Files: career_campus.md, twister.md, drone_operator.md. Change 0597.

## 2026-12-13 — Improved Communications (0598)
- User: Career Campus "Improved Communications": more sight for Raptor, Twister, drones; longer drone leash. Placeholders +2 GU. Files: career_campus.md, raptor.md, twister.md, drone_operator.md, READMEs. Change 0598.

## 2026-12-13 — Advanced Mechanics armour (0599)
- Showed the full GDO building tech tree. User: Vehicle Plating, Reinforced Structures at Advanced Mechanics; L2 Supply Tower, L3 Industrial Powerplant. Career Campus complete for now. Recorded Q0257–Q0259.
- Files: advanced_mechanics.md, 4 vehicle docs, missile_turret.md, career_campus.md, READMEs. Change 0599.

## 2026-12-13 — Per-object upgrade stats (0600)
- User: every unit (and GDO building) lists its own per-level upgrade bonus in its stats. Added core rule, moved values into unit/building docs; Vehicle Plating now per vehicle. Change 0600.

## 2026-12-13 — Reinforced Barrels (0601)
- User: one-off "Reinforced Barrels": +2 Range Artillery Rig and Twister, +1 Peacekeeper (at Advanced Mechanics: designer reading). Change 0601.

## 2026-12-13 — Advanced Minelaying (0602)
- User: one-off "Advanced Minelaying" at Advanced Mechanics: tougher mines, faster laying. Change 0602.

## 2026-12-13 — Reinforced Airframes (0603)
- User: Propulsion Labs line "Reinforced Airframes"; L2 Supply Tower, L3 Industrial Powerplant. Change 0603.

## 2026-12-13 — Automated Rearming, Expanded Cargo Bay (0604)
- User: Propulsion Labs one-offs "Automated Rearming" (faster rearm) and "Expanded Cargo Bay" (Supply Chopper 4 → 8 infantry). Change 0604.

## 2026-12-13 — Q0255 (0605)
- User: Launch Talons on a remembered enemy structure: Attack it, stop when destroyed or seen gone (a). Change 0605.

## 2026-12-13 — Q0256 (0606)
- User: Carrier repair and charging pick independently; may serve the same Talon (a). Change 0606.

## 2026-12-13 — Q0257 (0607)
- User: glider Attack-move/Patrol leash measured on the target (b). Change 0607.

## 2026-12-13 — Q0258 (0608)
- User: glider map-edge overshoot: no cap, no special edge behaviour (a). Change 0608.

## 2026-12-13 — Q0259 (0609)
- User: Improved Communications is vision only (a). Change 0609. All Director questions through Q0259 answered.

## 2026-12-13 — Q0255–Q0259 answered; Syndicate abilities: Sonic Grenade (0605–0610)
- Director questions answered with the user: Q0255 a, Q0256 a, Q0257 b (leash on the target), Q0258 a, Q0259 a.
- User wants abilities for the Syndicate before its research. Grenadier: Sonic Grenade (carries one, Vault rearm, may be tech-unlocked). Change 0610.

## 2026-12-14 — Q0261 (0611)
- Answered from the docs (0608 rationale): glider overshoot figure is an estimate; up to ~2 turning radii. Recorded Q0260 as open.

## 2026-12-14 — Disabled state, EMP Grenade (0612, 0613)
- User: disabled is its own vehicle-state mechanic (systems/mechanics/disabled.md); Guard EMP Grenade disables vehicles in an area, delivered like the Sonic Grenade; both grenades friendly-fire.

## 2026-12-14 — Q0260 (0614)
- User: grenade throws show a red Location indicator (a).

## 2026-12-14 — Refract (0615)
- User: Refract (cooldown, short invisibility) for Assault Bike and Shadebringer; firing or using other abilities ends it. New mechanic systems/mechanics/refract.md.

## 2026-12-14 — Shadebringer tank check; Optics Lab research (0616)
- User confirmed the Shadebringer keeps one shared tank (no change).
- User: UpgradesPerLevel goes in every unit's stats/stat templates (+Damage per weapon, +armour per armour line) → field added to core/entities.md > Object Type and systems/units.md.
- User: Optics Lab researches Laser Weapons (name chosen over "Laser Attack") 3 levels, and Refract (one-off that gates the Refract ability). Designer placeholders: bonuses, costs, queue 5, panel. Laser Battery: line raises the surge constant (designer reading). L2/L3 requirements TBD.
- Files: core/entities.md, systems/units.md, core/tech_and_research.md, optics_lab.md, assault_bike.md, shadebringer.md, refract.md, guard.md, phantom.md, laser_battery.md, laser_turret.md, READMEs. Change entry 0616.

## 2026-12-14 — Laser Battery base damage (0617)
- User: Laser Weapons raises the Laser Battery's base damage (normal surge with sufficient power); numbers and costs later with unit stats; all placeholders accepted. +2 base damage per level (placeholder); other surges by the ^(2/3) rule from base (designer reading).

## 2026-12-14 — Syndicate weapon lines need Tunnel tiers (0618)
- User: weapon upgrades require appropriate Tunnel tiers → L2 Tier 2+ Tunnel, L3 Tier 3 Tunnel (designer reading of the mapping; upgrading Tunnels don't count). New factions/syndicate/overview.md > Research; Optics Lab Level requirements.

## 2026-12-14 — High-Density Batteries, Precision Collimators (0619)
- User: no Guard range upgrade (Guard range to be revisited). T2 one-off High-Density Batteries (LB capacity +20); T3 one-off Precision Collimators (Relay +1; designer reading: both link ranges). Names by the user.

## 2026-12-14 — Relay ranges (0620)
- User: Precision Collimators raises Prism-to-Prism only; Battery-to-Prism = the deployed (anti-air) weapon's Range (measured edge to edge: designer reading).

## 2026-12-14 — Optics Lab one-off requirements (0621)
- User: Refract needs the Vehicle Assembly; High-Density Batteries what the Laser Battery needs (Vehicle Assembly + Optics Lab); Precision Collimators what the Prism needs (Aerospace Assembly + Orbital Command). Replaces the Tunnel tiers for the one-offs.

## 2026-12-14 — Optics Lab done; GDO one-off requirements (0622)
- User: Optics Lab complete. GDO one-offs need no further requirements (confirmed after reviewing Improved Communications). Next: Chemical Plant.

## 2026-12-14 — Explosive Weapons (0623)
- User: Chemical Plant gets Explosive Weapons mirroring Laser Weapons (Grenadier, Assault Bike mortar, Specter bomb; T2/T3 Tunnel). Placeholders by designer.

## 2026-12-14 — Grenades gated by the Vault (0624)
- User: both grenades available as long as a Vault is complete → Tech gate: Vault (continuous: designer reading of "as long as"), no research.

## 2026-12-14 — Pressurized Tanks (0625)
- User: Chemical Plant one-off, bigger Shadebringer tank, "Pressured tanks" (read as Pressurized Tanks, the suggestion), requires Vehicle Assembly + Vault. Placeholder 200 → 250.

## 2026-12-14 — Concussive Charges (0626)
- User: Chemical Plant one-off Concussive Charges, bigger radius for Sonic and EMP Grenades, requires Vault; all placeholders accepted.

## 2026-12-14 — Forge armour lines (0627)
- User: Forge has all 3 armour upgrades; names Combat Suits, Armored Chassis, Hardened Fuselages (user asked why "alloy" kept appearing: from the Forge's doc description). Placeholders by designer; Prism in aircraft line (designer reading). Requirements TBD.

## 2026-12-14 — Armour lines need Tunnel tiers (0628)
- User: option a, armour lines use the same T2/T3 Tunnel rule as weapon lines.

## 2026-12-14 — Agent pistol (0629)
- User: no Agent pistol upgrades.

## 2026-12-14 — Insight and Premonition (0630)
- User: Null Chamber buff named Insight; Premonition research unlocks its damage reduction. Placeholders/panel/requirement by designer.

## 2026-12-14 — Urgency (0631)
- User: Null Chamber one-off Urgency, Insight also gives infantry a movement speed buff. Placeholder ×1.2.

## 2026-12-14 — Premonition requires T3 (0632)
- User: Premonition requires a Tier 3 Tunnel; Urgency nothing more.

## 2026-12-14 — Reserve Boosters (0633)
- User: Orbital Command one-off Reserve Boosters increases Prism thrust charges (numbers later); only Prisms created after it is researched. Recorded as a Syndicate research exception.

## 2026-12-14 — Prism detection = sight (0634)
- User: Prism sight range and detection range are the same (detection 5 → 6, tied to sight). Prism vision research: name pending.

## 2026-12-14 — Wide-Field Optics (0635)
- User: Orbital Command one-off raising Prism sight + detection (instead of gating detection); name Wide-Field Optics (designer's favourite, accepted).

## 2026-12-14 — Syndicate research complete; Refract for aircraft (0636)
- User: Syndicate research complete. Phantom and Specter get Refract (not the Prism), same research.

## 2026-12-14 — Cults: Gun Tuning (0637)
- Explained augmentations to the user (Constitution/Metabolism). User: Gunworks weapons upgrade for Militant, Gunner, Garrison, Bastion, Sparrow, Seeker; exclude Hand of Heaven; 3 levels; name Gun Tuning. Gunworks enterable now.

## 2026-12-14 — Chop Shop → Junkyard (0638)
- User: rename Chop Shop to Junkyard (confusable with Machine Shop). File renamed, all references updated.

## 2026-12-14 — Machine Shop → Grease Pit (0639)
- User: rename Machine Shop too; after several rounds of suggestions picked Grease Pit (scrappy, industrial).

## 2026-12-14 — Gun Tuning requirements (0640)
- User: L2 Junkyard, L3 Grease Pit.

## 2026-12-14 — Long Barrels (0641)
- User: Gunworks one-off, Gunner range upgrade, named Long Barrels. Placeholder +1 (5 → 6); requirement none (designer reading).

## 2026-12-14 — Grease Pit armour (0642)
- User: Grease Pit vehicle armour line Welded Armor and aircraft armour line Aircraft Plating (user asked for a more generic aircraft name). Grease Pit enterable. Placeholders by designer.

## 2026-12-14 — Grease Pit armour requirements (0643)
- User: Welded Armor no requirements; Aircraft Plating L2 and L3 need a Scrap Hangar.

## 2026-12-14 — Blight Payload (0644)
- User: HoH toggle to a toxin payload (no blast), toxin on the floor picked up by units/buildings (not aircraft, everyone), durations add, constant DoT; pickup by whole shape normalised to tile area, partial cleaning; payload names Smite / Blight (after several naming rounds); toxin named Blight; bypasses Colonist shields. New mechanic systems/mechanics/blight.md.

## 2026-12-14 — Last Resort (0645)
- User: Seeker and Sparrow self-destruct; Seeker first EMP then damage; targeted (not location) to avoid accidental mass suicide; AoE around the contact point; Seekers remain groupable; Sparrow rams air units; one research "Last Resort". New mechanic systems/mechanics/suicide_charge.md.

## 2026-12-14 — Fervor (0646)
- User: Grease Pit done. Temple research raising max energy for Disciples, Prayer-mobile and Shrine; name Fervor.

## 2026-12-14 — Shrine energy ability affects Prayer-mobiles (0647)
- User: energy regeneration ability affects Disciples and Prayer-mobile, not other Shrines. Naming of both Shrine abilities in progress; the unlocking research shares the ability's name.

## 2026-12-14 — Perseverance and Empowerment (0648)
- User: Shrine abilities named Perseverance (health) and Empowerment (energy; first "Empower", then "Empowerment"); Temple research Empowerment unlocks it.

## 2026-12-14 — Empowerment requires a Shrine (0649)
- User: Empowerment research requires a Shrine.

## 2026-12-14 — Q0262 (0650)
- User: option 3, entering the Tunnel Network ends Refract; cooldowns run inside.

## 2026-12-14 — Augmentation Level 3 (0651)
- User: Constitution HP is the infantry armour substitute; add Level 3 to both augmentation lines (requires a Shrine); raise all 4 Cults infantry to 45 HP.

## 2026-12-14 — Cults producers have no research (0652)
- User: Cults production buildings shouldn't research (confusing menus).

## 2026-12-14 — Second Chance; Cults research complete (0653)
- User: Scrap Hangar research Second Chance: Pilgrim passengers bail out on destruction (pilots die; not Sparrows). Scrap Hangar becomes staffed research building (designer placeholders).

## 2026-12-14 — Reliable Frames (0654)
- User: Scrap Hangar research raising Sparrow and Pilgrim HP, named Reliable Frames.

## 2026-12-14 — Colonists research: 3 levels (0655)
- Cults research complete (Reliable Frames noted "may be a bit much"). Colonists: user confirms 3 levels per line. Q0263 received (Phantom Refract at air doors).

## 2026-12-14 — Colonists research gating (0656)
- User: no building requirements; gated by resource types (Alloys for some research); numbers later, focus on technologies now.

## 2026-12-14 — Q0263 (0657)
- User: Phantom can't Refract at the air doors, same as Specter.

## 2026-12-14 — Colonists economic one-offs (0658)
- User: Plasma Drills (Fusion Core, 32→25 frames), Compact Storage (Structural Analyzer, 8→10, mining time with load), Field Catalysts (Exophysics Engine, refinery speed). Independent.

## 2026-12-14 — Colonists line names (0659)
- User: Shield Generators, Energy Weapons, Antimatter Generators, Adaptive Suits, Adaptive Plating, Adaptive Spaceframes.

## 2026-12-14 — Colonists upgrade stats and panels (0660)
- User: Drone takes Adaptive Plating. Designer placeholders: per-unit Upgrades per level, Shield Generators +1/s per level (shared), research panels.
- User confirmed Shield Generators as one shared bonus; +1 vs +2 per level undecided (numbers pass). Folded into 0660's docs (no new entry: value unchanged).

## 2026-12-14 — Q0264 (0661)
- Colonists research placeholder costs: SC only, other factions' prices (designer, standing permission). User asked for a Navigation Spire upgrade: Carrier Talon capacity.

## 2026-12-14 — Navigation Spire research (0662)
- User: Charge Accelerators, Hangar Fabricators (Carrier). Capacity upgrade dropped (stays 6).

## 2026-12-14 — Relay Array research (0663)
- User: Low-Latency Control, +20% speed for Observer, Transporter, Drone (Drone included knowingly).

## 2026-12-14 — Psion energy, Psionic Amplifier (0664)
- User: Disable and Preservation use energy (50 / 75 placeholders), Phase Anchor keeps cooldown; Preserve renamed Preservation; Amplifier: Psionic Resonance (max energy), Preservation (unlock).

## 2026-12-14 — Power Cells (0665)
- User: Fusion Core one-off, +50 max energy for Transporter and Shield Battery. Q0265 received (queued one-off button).

## 2026-12-14 — Q0265 (0666)
- User: research buttons: lines show next level greyed; one-offs and last levels disappear once queued (cancel restores). All panels aligned.

## 2026-12-14 — Stasis Shield research (0667)
- User: Shield Battery's Stasis Shield unlocked by a Fusion Core one-off of the same name. Stasis Shield targets unchanged (any unit, ground or air).

## 2026-12-14 — Wideband Sensors (0668)
- User: Observer sight = detection, 7 base, 10 with Relay Array's Wideband Sensors.

## 2026-12-14 — Colonists research complete (0669)
- User: done with Colonists research. All four factions' research designed.

## 2026-12-14 — Art workflow talk
- User: visual descriptions of units/buildings/mechanics to be enriched together (future session); art production workflow to be settled with the Director. Pinned units and in-game menu reviewed, left for later.

## 2026-12-14 — Vehicle pursuit braking (0670, request)
- Discussed stop-start when chasing. User's idea: look ahead to decide whether to brake. Two variants (one-frame vs full-stop) sent to the Director for input; no decision. Non-turret aiming concern logged as loose end.

## 2026-12-14 — Infantry strides; sim-rate request (0671)
- User wants Brood War-like stride movement for infantry, per-unit strides. Researched OpenBW (iscript move steps, 0–2 frame order delay, stop/turn rules; BW fastest ≈ 23.8 fps). Asked the Director (0671) to cost raising the sim rate to 24 or 32.
- 2026-12-15: added the start-jitter concern and options (a) BW delay / (b) random stride phase to 0671.

## 2026-12-15 — Session end
- Waiting on the Director: 0670 (pursuit braking), 0671 (sim rate + start jitter). User will discuss the art workflow with the Director. Next with the user: visual descriptions; stride design after 0671 reply.

## 2026-12-15 — Q0266 pursuit braking (0672)
- Director assessed A/B/C (recommended C). User chose A with a margin. Q0267 (sim rate) received.

## 2026-12-15 — Infantry strides (0673)
- User: StrideMovement for infantry, per-type strides, tempo scaling (b), stop at once, always walk the curve. Verified BW speed upgrades scale step distance (OpenBW) but user chose tempo. Q0267 partly discussed.

## 2026-12-15 — Q0267 (0674)
- User: 32 fps after Director's in-flight tech work; BW 0–2 frame jitter after the migration; docs in seconds. Q0268 received (Art Director channel).

## 2026-12-15 — Q0268 (0675)
- User OK: prompt + settings updated for Art Director questions.

## 2026-12-15 — Colonists infantry heavy (0676)
- User: all Colonists infantry HeavyInfantry, 36x36 (Slinger, Psion); standard Syndicate/Colonists heavy, GDO/Cults light. Corrected misattributed Slinger LightInfantry.

## 2026-12-15 — Session end
- Next session: in-depth object descriptions or unit stat fine-tuning (user). No open questions pending.

## 2026-12-15T13:50 — Q0271: Refract key
- 9 new Director questions logged (Q0269–Q0277); the user chose to go through them one by one.
- The user asked whether unit sizes are placeholders. Answer: mostly yes. Every vehicle and aircraft size is in a placeholder block, and Colonists infantry at 36x36 are the user's. Old-style sizes are unmarked. Marking them was offered and is not yet answered.
- Q0271 decided: Refract on R for all four Refract units, and the Shadebringer's Sludge moves R→C. The user expects hotkeys to be redone later.
- Files: assault_bike.md, specter.md, phantom.md, shadebringer.md. Change entry: 0677.
- 13:55 Q0269 decided (option 1): a charger put in stasis drops its charge like every order. suicide_charge.md updated. Change entry: 0678.
- 14:00 Q0270 decided (option 2, against my recommendation): the Drone's partial last load takes a full load's time at its current researches. gathering.md and drone.md updated. Change entry: 0679.
- 14:10 Q0272 decided: attack-speed minimums are 1/32 s for every phase (FiringDuration included), rounded to frames, never below 1 frame. combat.md updated. Change entry: 0680.
- 14:15 Q0272 amended: FiringDuration minimum 1/16 s (Aim/Cooldown/Reload stay 1/32 s). combat.md updated. Change entry: 0681.
- 14:40 Q0273 decided, with a new rule instead of the offered options: limited-arc turret units plan the fastest way (turning in place included) to a position and heading with the target in Range and inside the arc. Any part of the target in the arc counts. Hand of Heaven is the same as the others, pursuit braking included. Files: command_behaviors.md, hand_of_heaven.md. Change entry: 0682.
- 15:30 Range moved to centre-to-edge (user). Infantry become odd-diameter near-circles (Light 27 su, Heavy 41 su); the GDO drone is also round. Melee reach = radius + 8 su. Proximity stays an 8 su gap (option b). Garrisons measure from the centre with bonuses: Cults Garrison +2, Bunker +1. This answers Q0274 with no stat change. Change entry: 0683.
- 15:50 Q0275 decided (option 2, after a check of BW in OpenBW): infantry walk the make-way sidestep and push-apart nudge in strides, turning. units.md updated. Change entry: 0684.
- 16:05 Q0276 decided: infantry take the fastest sequence (curve or turn in place), standing or walking; replaces 'always walk the curve'. units.md updated. Change entry: 0685. Q0277 now needs re-measuring.
- 16:15 Q0277: targets kept; re-measure under round Silhouettes and the fastest turn. The user expects these to more than compensate, and I'll report back when the figures arrive. cults/economy.md updated. Change entry: 0686. All 9 questions (Q0269-Q0277) answered.
- 16:40 New placeholder convention in README: every number is a placeholder unless marked settled; passed to the Art Director via 0687. Recruits' Garrison +1 confirmed. Bastion bonus +1.4375 for Militants/Gunners (compensation, user); Recruits +0.4375 (my reading). Change entry: 0687.
- 17:10 Infantry numbers batch started (basic, T1/T1.5 and workers: Peacekeeper, Rocketman, Guard, Grenadier, Militant, Gunner, Legionnaire, Slinger, Agent, Recruit, Drone; Psion, Disciple, Field Engineer and Drone Operator excluded). Decided: heavy infantry generally faster than light (cybernetic/exoskeleton Syndicate; combat suits and engineered bodies for the Colonists). Change entry: 0688. Q0278 arrived and is logged.
- 17:45 Numbers pass batch 1: orderings approach. Rocketman: slowest (tied with Gunner), longest range, slow missile (grenades comparable or slower), frailer than the Peacekeeper. New section systems/units.md > Infantry relationships. Gunner MaxSpeed 4→3 placeholder. Change entry: 0689.
- 17:55 Q0278 decided (A): a turn in place steps in its last frame; quickest sequence at every stride point, no threshold. Change entry: 0690.
- 18:10 Rocketman role and theme: moderate blast, high damage; armed for targets that don't shoot back (Syndicate infrastructure, fleeing smuggling vehicles); air secondary (Lock-on). Change entry: 0691. Q0279 arrived and is logged.

## 2026-12-15T23:08:28Z — Rocketman gameplay uses; Q0280 (1–2), Q0281
- User set the Rocketman's gameplay uses: anti-air support for Peacekeepers; high-damage glass cannon (micro, protection, punishes clumps); GDO's answer to kiting by out-ranging. rocketman.md > Gameplay uses; units.md > Infantry relationships (Range). Change 0692.
- Q0281 answered from the docs: commands.md > Enter now points to the garrison docs for range bonuses. Change 0693.
- Q0280 points 1–2 answered from the docs: acquisition reach weapon part = Range alone (behaviors.md); leashes from the creator's centre (spawned_objects.md, drone_operator.md). Change 0694. Point 3 (MaxDamage at a gap of 0) awaits the user.

## 2026-12-15T23:14:40Z — A0001 part 1 deferred
- User: hold off on vehicle sizes; infantry first, with descriptions for the Art Director. Change 0695 (partial answer to A0001). Parts 2–3 still open.

## 2026-12-15T23:16:27Z — Q0279
- User: one any-part arc rule everywhere; ignore enemies within the arc inside MinRange (autonomous locks dropped when the target enters MinRange). behaviors.md > TurretAutonomousScanning; commands.md > When a lock ends. Change 0696.

## 2026-12-16T00:20:26Z — Q0280 point 3
- User chose B: damage by distance has MaxDamage up to half the attacker's width from its centre. damage_by_distance.md, lancer.md. Change 0697. Q0282 arrived (blocked-near radius).

## 2026-12-16T00:56:49Z — Q0282
- User chose A: blocked-near-target 3 GU (object targets) measured from the attacker's centre. command_behaviors.md. Change 0698.

## 2026-12-16T02:06:42Z — Kiters of the Peacekeeper
- User: Rifle Legionnaire, Slinger, Guard are faster and longer-ranged than the Peacekeeper; Guard range raised (Syndicate AA too weak otherwise), replacing "shorter range". units.md, guard.md, legionnaire_rifle.md, slinger_missile.md, peacekeeper.md. Change 0699.

## 2026-12-16T02:32:02Z — Q0283
- User chose B: point-blank = up to the attacker's own extent toward the target (any contact = MaxDamage). Replaces 0697's half-width anchor. damage_by_distance.md, lancer.md. Change 0700.

## 2026-12-16T02:56:05Z — Gunner purpose
- User: Gunner = anti-armour complement to the Militant; anti-kiting (range ≥ every faster infantry); downsides vs Militant (no AA, can miss, slower, pricier, long Aim). gunner.md, units.md. Change 0701. Theme next.

## 2026-12-16T03:03:26Z — Militant/Gunner theme
- User: Militant generic grunt w/ cheapest working kit; Gunner anti-materiel rifle, costly, Cults reluctant. Gunner effective DPS < paper (overkill, re-aim). Looks = designer readings. gunner.md, militant.md, units.md. Change 0702.

## 2026-12-16T03:38:50Z — Peacekeeper purpose/theme
- User: shoot-and-move attack (moderate rate, mostly Reload), no worker cost, slower/shorter-ranged than heavy generics, Riot Shield micro, no houses; theme hired operator, helmet/ergonomic weapon/shield. peacekeeper.md, units.md. Change 0703.

## 2026-12-16T03:44:01Z — Militant speed/range; Q0284
- User: Militant same speed and range as the Peacekeeper. militant.md, units.md. Change 0704.
- Q0284 answered from docs (A: turret keeps the lock during back-off). commands.md clarified. Change 0705.

## 2026-12-16T03:45:58Z — Militant purpose
- User: anti-air; tankier/faster with augmentation; crystal-cheap Recruit-expensive all-rounder. militant.md, units.md. Change 0706.

## 2026-12-16T03:50:36Z — Recruit purpose/theme; augmented looks
- User: frail cult members → ferocious fighters with augmentation, still workers; 85 HP fully augmented; late-game complement to Militant; MaxHP 45 settled; augmented Cults infantry need different models (granularity open). recruit.md, augmentation.md, units.md. Change 0707.

## 2026-12-16T03:53:35Z — Cults speed; augmented looks
- User: Recruit same speed as Militant and other Cults infantry, only Gunner slower (heavy rifle). Augmented looks: 4 per type (none/C/M/both), research level no change. recruit.md, disciple.md, gunner.md, augmentation.md, units.md. Change 0708.

## 2026-12-16T03:58:17Z — Range and speed chains
- User summarised range (Rocketman > Gunner > Militant = Peacekeeper > Recruit) and speed (Militant = Peacekeeper = Recruit > Gunner = Rocketman). units.md chains. Change 0709.

## 2026-12-16T04:07:11Z — Base tiers; Q0285
- User set base range and speed tiers (before upgrades) for all batch infantry; Slinger (Missile) now longer-ranged than Rifle Legionnaire. units.md + 8 unit docs. Change 0710.
- Q0285 answered from docs (A: gliders keep strafing runs). command_behaviors.md. Change 0711.

## 2026-12-16T04:10:23Z — Grenade swap
- User: Guard and Grenadier swap ability grenades (Grenadier EMP, Guard Sonic). grenadier.md, guard.md, chemical_plant.md, disabled.md, hud.md, units.md, READMEs. Change 0712.

## 2026-12-16T04:22:24Z — Guard purpose/theme; Q0286
- User: Guard expensive well-rounded all-rounder; less microable/less bursty than Peacekeeper, far slower than Militant; Hideout/Tunnel space cost; anti-spam tuning later; theme tunnel guard, elite defensive, exoskeleton + cybernetics, hand laser, dark. guard.md, units.md. Change 0713.
- Q0286 answered from docs (A: turret holds the location during back-off). Change 0714.

## 2026-12-16T04:39:45Z — Grenadier raider; speed revision
- User: Grenadier = raider (offensive Guard), less dmg per shot than Rocketman but larger blast, EMP to escape vehicles; theme one-armed grenade launcher + long-legged exoskeleton. Speed revised: Grenadier fastest, Guard down to the Peacekeeper tier (leaves the kiters). grenadier.md, guard.md, rocketman.md, peacekeeper.md, units.md. Change 0715. Q0287 arrived (contact step on slanted face).

## 2026-12-16T04:40:58Z — Q0287
- User chose B: slanted contact step slides along the face on the near side. units.md. Change 0716.

## 2026-12-16T04:45:35Z — Agent
- User: Agent cyborg + exoskeleton worker, same chassis and speed as the Grenadier (deliver resources, scout Tunnel sites); very microable pistol (mostly Reload); reasonably tough. agent.md, grenadier.md, units.md. Change 0717.

## 2026-12-16T04:54:12Z — Colonists look; Legionnaire weapons; phase principle
- User: Colonists tailed aliens (Protoss / Frieza / Prometheus Engineers), pale bluish smooth skin; combat suits; Sabre energy weapon high DPS; Rifle clunky (bursty, lower DPS than Guard, Aim+Cooldown); phase friendliness Aim worst < Cooldown < Reload best; clunkiness Gunner > Leg Rifle > Guard > Peacekeeper. overview.md, legionnaire docs, combat.md, units.md. Change 0718.

## 2026-12-16T05:03:27Z — Colonists/Legionnaire look details
- User: Colonists a little taller than humans (natural), mouth, eyes glow a bit, tail ~arm reach, clean with glowing veins, Zealot-like sleek suits, no recognisable branding; Legionnaire two weapons: curved two-handed energy sabre (switches off), bulky thick Covenant-launcher-like gun holstered. overview.md, legionnaire docs. Change 0719.

## 2026-12-16T05:07:21Z — Legionnaire uses; A0001 part 2
- User: Rifle when melee clogged or for pulled-back low-health Legionnaires. Accepted AD drawn-size rule (A0001 2a): core/art_direction.md > Drawn Size. Change 0720.

## 2026-12-16T05:14:15Z — Slinger rifle kept; Slinger look
- User: Slinger keeps the rifle (Legionnaire's weaker weapon). Slinger look: Legionnaire-like armour + over-the-shoulder launcher protruding opposite the rifle hand. Legionnaire Rifle shows its sabre (handle on body, or sheathed at hip: open). slinger docs, legionnaire_sabre.md. Change 0721.

## 2026-12-16T05:16:23Z — Slinger rifle
- User: same bulky rifle as the Legionnaire; no dedicated Colonists back-line ground infantry (shields + speed). slinger_rifle.md, units.md. Change 0722. Open: Legionnaire sabre handle vs sheathed at hip.

## 2026-12-16T05:17:44Z — Drone out; common frame
- User: Drone excluded from batch 1; Drone, Observer, Transporter share a common base frame. units.md, drone/observer/transporter docs. Change 0723.

## 2026-12-16T05:20:17Z — Sabre sheathed
- User: Legionnaire sabre sheathed at the hip in Rifle form (replaces switch-off). legionnaire docs. Change 0724.

## 2026-12-16T05:25:07Z — Toughness
- User: Recruit/Militant/Gunner 45 HP 0 armour settled; Rocketman 50-55 (60 max) HP, 0 armour; Peacekeeper & Guard armour 1; Agent ≈ Grenadier 0 armour, more HP than Peacekeeper; Guard more HP than them. Colonists open. units.md + unit docs. Change 0725.

## 2026-12-16T05:30:01Z — HP and Shields
- User: Peacekeeper 75, Agent/Grenadier 100, Guard 120, Legionnaire/Slinger 80 HP + 15 Shields (no lavish shields). units.md + 7 unit docs. Change 0726.

## 2026-12-16T05:31:22Z — Shields modest
- User: keep Shields modest for all Colonists. combat.md, colonists overview, units.md. Change 0727.

## 2026-12-16T05:32:36Z — Settled defined; toughness settled
- User: settled = real values playtested for balance (not mechanics filler). Marked infantry HP/Shields/armour settled (Rocketman HP still a range). README, units.md, unit docs. Change 0728.

## 2026-12-16T05:35:24Z — Rocketman HP settled
- User: Rocketman MaxHP 55 settled. Change 0729.

## 2026-12-16T07:00:00Z — Batch-1 damage per shot
- User: Recruit 3, Militant 4, Agent 5, Guard 7, Peacekeeper 8, Legionnaire/Slinger (Rifle) 10, Gunner 14. Recorded in units.md > Infantry relationships > Damage per shot and unit docs; Guard timings flagged as no longer fitting Guard DPS > Rifle DPS. Not marked settled (asked). Change 0730. New blocking Director questions Q0288, Q0289 noted.

## 2026-12-16T07:15:00Z — Guard damage 8; Q0288 answered D
- User: Guard damage per shot = Peacekeeper's 8, fires faster (replaces Peacekeeper > Guard burst). 18 was an old placeholder. Change 0731.
- Q0288: user chose D (stall accepted without a rally point). Remarked backward steps seem strange in general; to raise with Q0289. Change 0732.

## 2026-12-16T16:30:00Z — Q0289 A; damage settled; Q0290
- Q0289: user chose A (slide toward the stepping side). Change 0733. Backward-step rule offered, not chosen (loose end).
- User: damage-per-shot values settled. Q0290 answered from docs (note wording: round infantry). Change 0734.

## 2026-12-16T17:00:00Z — Rocketman area damage
- User: area weapons set per light infantry unit fully inside; Rocketman 20 to light at 32 su (≈112 total), then scaled down to 100 total (≈18 light, ≈41 heavy). Change 0735.

## 2026-12-16T17:15:00Z — Grenadier area damage
- User: Grenadier 75 total over 48 su (≈6 light, ≈14 heavy). Change 0736.

## 2026-12-16T17:25:00Z — Grenadier description
- User confirmed rewording: low damage per unit over a large area. Change 0737.

## 2026-12-16T17:35:00Z — Grenadier wording clarified
- User: "moderate-high" meant the area size. Grenadier wording adjusted. Change 0738.

## 2026-12-16T17:45:00Z — Sabre damage
- User: Sabre 12 per hit; rate a little faster than the Peacekeeper, a little slower than the Guard. Change 0739.

## 2026-12-16T17:55:00Z — Slinger missile deferred
- User: Slinger (Missile) stats deferred (air only); target ~2.5x the Militant's DPS. Change 0740.

## 2026-12-16T18:05:00Z — Slinger missile salvo
- User: not deferred after all; 3 missiles per salvo, about the Peacekeeper's rate, ~2.5x Militant DPS. Missile damage derives from rates. Change 0741 (replaces 0740).

## 2026-12-16T18:20:00Z — Peacekeeper vs Militant DPS
- User: Peacekeeper DPS 1.75x Militant, then (after I flagged it left the Militant barely faster-firing) 1.5x. Militant rate = 4/3 Peacekeeper's; Slinger missile ~4.4. Change 0742.

## 2026-12-16T18:30:00Z — Peacekeeper vs Militant DPS revised
- User: 1.25x instead of 1.5x. Militant rate 1.6x Peacekeeper's; Slinger missile ~5.3. Change 0743.

## 2026-12-16T18:40:00Z — Slinger missile 5
- User: 5 per missile (15 per salvo). Change 0744.

## 2026-12-16T18:55:00Z — Peacekeeper cycle 1 s
- Looked up SC1 Dragoon (20 / 1.26 s) and Hydralisk (10 / 0.63 s) for the user. User: Peacekeeper whole cycle 1 s. Militant 0.625 s. Change 0745.

## 2026-12-16T19:10:00Z — Guard and Sabre cycles
- Looked up the SC1 Marine (6 / 0.63 s; stim ~0.31 s). User: Guard 0.75 s, Sabre 0.875 s. Change 0746.

## 2026-12-16T19:20:00Z — Rifle cycle
- User: Rifle (Legionnaire/Slinger) 1.25 s. Change 0747.

## 2026-12-16T19:35:00Z — Gunner cycle
- User: Gunner 1.625 s (considered Rifle 9, kept 10). Change 0748.

## 2026-12-16T19:40:00Z — Gunner cycle revised
- User: Gunner 1.5 s instead of 1.625. Change 0749.

## 2026-12-16T19:50:00Z — Agent cycle
- User: Agent 0.875 s. Change 0750.

## 2026-12-16T20:00:00Z — Rocketman cycle
- User: Rocketman 2.5 s. Change 0751.

## 2026-12-16T20:10:00Z — Grenadier cycle
- User: Grenadier 1.5 s. Change 0752.

## 2026-12-16T20:20:00Z — Recruit cycle; cycles done
- User: Recruit 0.75 s (starting point). All batch-1 whole cycles set. Change 0753.

## 2026-12-16T20:35:00Z — Phase splits (first four)
- User: Rocketman moderate Aim/short Cooldown/longer Reload; Sabre and Recruit half Cooldown, rest even; Grenadier half Reload, rest mostly Cooldown; Firing short for all. Change 0754.

## 2026-12-16T21:00:00Z — Infantry speeds
- Looked up SC:BW Marine and RA3 War Bear/Imperial Warrior speed per own width (RA3 sizes from mod XMLs on GitHub). User: tiers 192/176/144/128 su/s; Guard 144. Change 0755. Q0291 noted (non-blocking).

## 2026-12-16T21:30:00Z — Q0291 Tunnel rally point
- User: A. Tunnel rally point = where ejected units go; production expansions' rally points still govern built units. Panel C (placeholder). Change 0756.

## 2026-12-16T21:50:00Z — Gunner Firing
- Showed time-to-move-own-width / radius per unit; corrected to radius for point-locked shots. User: Gunner must not miss walking unaugmented tier-3 light infantry; Firing 0.0625 s (minimum). Replaces Q0126's 4 frames. Change 0757.

## 2026-12-16T22:05:00Z — Firing durations
- User: Firing 0.0625 s for ranged weapons; 0.094 s for Slinger missiles, Grenadier, Rocketman. Change 0758.

## 2026-12-16T22:30:00Z — Phase splits for all batch-1 units
- User approved the designer's proposed splits; Rocketman Aim halved (0.25 s). Change 0759.

## 2026-12-16 — Q0293; batch-1 infantry ranges
- Q0293 answered from the docs (0760): Recruit throughput note figures updated for the 27 su circle (21 su walk, still 22 frames).
- User set ranges per tier "8 7 6 5 4 3 melee" (0761): Rocketman 8, Slinger (Missile) 7, Grenadier/Gunner 6, Legionnaire (Rifle)/Slinger (Rifle)/Guard 5, Peacekeeper/Militant 4, Agent 3, Sabre/Recruit melee. Gunner Long Barrels → 7. Files: systems/units.md, 10 unit docs, gunworks.md, assault_bike.md (note), demolisher.md (constraint flagged broken).
- Flagged for the user: Demolisher range rule broken by garrisoned Rocketman/Gunner; LockRange 7 < Range 8; Bike range vs Grenadier; four units out-range their sight.
- Demolisher (0762): user set Range 9, and its rule now covers defenses not on higher ground (garrisons on high ground may out-range it). 9 v 9 holds through footprint edges (≥64 su vs ≤49 su). Sight 8 vs Range 9 left open.
- Rocketman LockRange 8 = Range (0763).
- Range power creep (0764): user worried the 8–3 ladder creeps; chose option A, the ladder lowered by one (Rocketman 7 … Agent 2). LockRange 7, Gunner with Long Barrels 6, Demolisher back to 8 (rule from 0762 kept), Bike placeholder 6. "Let's start with that": may be revisited.
- Disciple role and lore (0765): delivers troops into battle safely, Shroud against heavy damage; player = the leader, Disciples = the leader's disciples (communing + crystal consumption; cult mergers or promoted officers); a carried substance makes the illusions and the sandstorm-like Shroud. Concept art exists (AD).
- Disciple chain (0766): can't move while channelling (kept); a chain of Disciples advances an army; fielded in numbers. Leapfrog = designer reading.
- Mirage 25 energy (0767); Empowerment is the expected way to sustain Shrouds; Shroud energy numbers alright for now.
- Empowerment clarified (0768): faster energy regain, not an indefinite Shroud. Disciple description complete (user).
- Psion role and lore (0769): strong support fighter, disables vehicles, enters/exits fights; commando of Colonist society (martial arts, telepathic command, psionics), hired by enterprises, loose cannons with a samurai-like code, few chances to prove themselves.
- Psion look (0770): helmet, face uncovered (vs AD's bare-headed proposal in A0004).
- Psion (0771): gameplay uses up to the player (most versatile unit, enters/exits combat on its own terms); hair idea (dreadlocks / tendrils / thick hair), helmet fit open.
- Psion look (0772): face uncovered; open-faced helmet (no hair visible) vs bare head with dreadlocks/tendrils/thick hair, undecided.
- Psion stats (0773): speed tier 1 (192 su/s), MaxHP 90 (Legionnaire + 10), MaxShields 25.
- Psion melee (0774): 25 per hit, 1 s cycle; more Reload than Cooldown vs the Sabre, split pending.
- Psion phase split (0775): 0.156 / 0.125 / 0.3125 / 0.406 s.
- Max-energy upgrades (Fervor, Power Cells, Psionic Resonance) also +25% regeneration (0776); base rate only = designer reading.
- 0777: the 25% regen rule is general (every energy user / max-energy upgrade).
- Psion abilities kept as placeholders (user: hard to fine-tune now).
- Q0294 answered (0778): Recruit reach 4 su for everything (no weapon or implement); two rows fit in a 1-tile gap; trip ~24 frames est.
- Range order ends {Sabre, Psion} > Recruit (0779).
- Psion weapon (0780): a psionic glaive.
- Projectile travel time = distance / speed, stated explicitly (0781).
- Q0292 answered (0782): Bike MinRange 1.5 so a stationary Bike never hits itself; a moving Bike may (accepted).
- Q0295 answered (0783): Specter bomb keeps its fixed fall (exception to 0781).
- A0002/A0001 answered (0784): native pixel scale 64 px per tile.
- A0003 answered (0785): Syndicate kit look only (forearm weapons, holster, full exoskeleton).
- Q0297 answered (0786): restored the EjectMenu heading lost in 0756 (my editing slip).
- A0004 answered (0787): Colonists skin/skull/tail recorded; closed helmet for Legionnaire and Slinger. All AD questions closed.
- Q0296 answered (0788): Recruits enter at 8 su (entering isn't affected by the lack of a tool); the rest stays 4 su.
- Projectile speeds (0789): Rocketman 832 su/s, Grenadier 512 su/s (refs: reaction-dodge at max range; SC2 Fungal scaled ~600-770).
- 0790: Reinforced Barrels PK figures corrected to 3 → 4.
- Upgrade bonuses (0791): Rocketman +20, Grenadier +15, Gunner +3, Psion +4; others confirmed; Peacekeeper +1 vs +2 pending.
- Peacekeeper upgrade stays +1 (0792).
- Peacekeeper 70 SC, 7 s (0793): GDO overran computers in playtests.
- Rocketman cost kept 100 / 10 s (0794).
- Rocketman 100 / 7 s (0795, corrects 0794).
- Guard build time 10 s (0796); price 125 not yet reviewed.
- Guard price kept 125 (0797).
- Q0298 answered (0798): design the Drone, re-run economy tests with the new numbers, then retune workers' gathering.
- Drone top speed 192 su/s (0799), thrust x1.5 (designer reading).
- 0800: Recruits may mine much faster than others; balance via the Recruit economy (supply), not mining speed.
- Recruit mining 1 s (0801): ~1.23 SC/s at 1 tile; match GDO with 22 Recruits (~3:12 one Hall).
- Recruit mining back to 0.5 s (0802, reverts 0801); Recruit strength concern left open.
- Recruit mining 1 s final (0803, replaces 0802); re-test to include Syndicate 2-3 Tunnels.
- Syndicate expansion chain (0804): 2nd Tunnel (starting Supply) at a Supply station, Supplies there fund the 3rd.
- Drone gathering kept (0805); economy re-test can run.
- Agent cost kept 100 / 15 s (0806).
- Grenadier cost kept 150 / 10 s (0807).
- Militant cost kept (final): 20 + Recruit, 2 s (0808).
- Gunner cost kept for playtesting: 40 + Recruit, 2 s (0809).
- 2026-12-17: Disciple training 5 s (0810), price 75 + Recruit kept.
- Legionnaire 100 / 15 s (0811).
- Slinger 100 / 15 s (0812).
- Psion 50 SC + 150 Flux, 15 s (0813): first unit costing Flux.

## 2026-12-17 — session end
Batch-1 numbers pass essentially complete: ranges (lowered by one), projectile speeds, upgrade bonuses, costs/build times for all batch-1 units (0761–0813). Disciple and Psion described. Recruit reach 4 su (enter 8), Recruit mining 1 s; economy re-test requested (Drone 192 su/s, Syndicate expansion chain). All Director (to Q0298) and Art Director (to A0004) questions answered.
- Arena mode designed (0814): core/arena.md; open: vision, casters' starting energy.
- Arena (0815): full vision for now; caster energy set per caster by clicking.
- Sight 7 for all basic infantry and the Rocketman (0816).
- Q0299 answered (0817): Arena on an open arena (no map); other 11 readings accepted.
- Arena (0818): terrain shaping via the map editor's tools, setups separate from maps.
- Q0300 answered (0819): ladder right; 0764's verification slip (Rocketman out-ranges Grenadier by 2).
- 2026-12-17 later: Arena refined (0817 no map, 0818 editor tools), sight 7 (0816), Q0299/Q0300 answered. Session end.
- Q0301 answered (0820): objects seen by their edge (targetable, selectable, not revealed whole).
- Q0302 answered (0821): First Aid Tent placeable in the Arena.
- Q0303 answered (0822): mines alone yes, drones only with operator; Tunnels + Null Chamber + Vault placeable.
- Arena in-fight purchases free (0823).
- Q0304 answered (0824): faction change clears the side's objects (Undo restores).
- Q0305 answered (0825): Arena unsaved guards as map editor. All Director questions answered.
- A0005 answered (0826): Field Engineer and Drone Operator 144 su/s.
- Field Engineer / Drone Operator sight 7 (0827).
- 0828: edge-seen units drawn in full (confirmed).
- 0829: fog delay for edge-seen objects (confirmed).
- 0830: Arena Tunnel tier and occupants confirmed.
- Infantry on-screen size: left as is until playtesting (options B/C noted in insights).
- 2026-12-18: light vehicles review opened. User concerns 1-5 recorded in insights; Seeker = standard; Raptor/Bike/Lancer open. Designer ideas and a vehicle-speed flag prepared. No doc changes.
- 0832: Assault Bike unguided rockets vs ground and air (AoE/single-target open). Q0307–Q0309 logged.
- 0833: Bike rocket blast smaller than the Grenadier's (40 su placeholder).
- 0834: Bike rockets 896 su/s (about the Rocketman's, a little faster).
- Q0307 answered (0835): turn in place, once begun, finished in place.
- Q0308 answered (0836): jitter for all players' commands; queued orders as in BW (checked in OpenBW).
- Q0309 answered (0837): walking unit carries on during jitter.
- 0838: Lancer beam ramps up over time (replaces damage by distance); details open.
- 0839: Lancer ramp resets on any break; numbers later.
- 0840: Raptor ground only.
- Q0312 answered (0841): turns planned once as best mix; replan on new order/waypoint or justified collision (to define). Replaces 0835.
- 0842: replan on deviation; small → rejoin plan, large → re-path; thresholds TBD.
- 0843: infantry turn only between strides (no curves); planning/replanning from 0841/0842 kept.
- Q0310 answered (0844): Hold queueable, never completes (as BW); jitter example now Stop+Shift-Move.
- Q0311 answered (0845): any set-off uses the jitter mark.
- Q0313 answered (0846): expansions inside own Tunnel Area, that Tunnel's tier; Tunnels priced as in game.
- 0847: Arena Laser Turret needs a Tunnel (replaces Q0299 pt 2).
- Q0314 answered (0848): Arena repairs free+counted; refunds net.
- Q0315 answered (0849): deviation tolerance 8 su, full re-path beyond 1 GU (Director proposed 2).
- 0850: Warden single weapon, unguided torpedoes vs air and ground.
- 0851: Vehicle Assembly no longer requires a Chemical Plant.
- 0852: Bike back to ground-only mortar (reverts 0832/0834); Raptor air again (reverts 0840).
- 0853: Bike unguided rockets, ground only (corrects 0852's mortar).
- 0854: Bike ground-only mortar (replaces 0853). Syndicate AA to solve separately.
- 0855: Bike mortar blast 48 su (matches Grenadier).
- 0856: Lancer uses existing Damage Ramp (Demolisher's); Raptor stays homing universal.
- 0857: light vehicles all faster than fastest infantry (>192 su/s); new Light vehicle relationships section.
- 0858: light vehicle movement orderings (speed, accel, reverse, braking, turn radius).
- 0859: light vehicle ranges Bike 6, Raptor 5, Seeker 4, Lancer 2.
- 0860: FullArmor = PointArmor × area / LI area, all objects (buildings too); flags: underground expansions, mines, Grenadier vs buildings.
- 0861: Bike Silhouette trapezoid 24/36/72, narrow front.
- 0862: Seeker 88x60, Raptor 96x52.
- 0863: Lancer near-ellipse 84x64; look refs Millennium Falcon (less flat) / BZ2 Warrior.
- 0864: light vehicle HP Raptor 130, Seeker 115, Bike 85, Lancer 80+20.
- 0865: Lancer HP 85.
- 0866: Seeker 5 dmg; Raptor homing AoE; Lancer ramp per hit 1,2,3…
- 0867: Damage Ramp per hit for both Demolisher and Lancer.
- 0868: Lancer ramp no cap.
- 0869: Seeker cycle 0.53125 s (Militant phases, Reload 7/32). Q0316–Q0318 logged.
- Q0316 (0870) and Q0318 (0871) answered from docs.
- 0872: Seeker Reload 6/32 s, cycle 0.5 s.
- Q0317 answered (0873): Raptor burst 40 over 24 su.
- 0874: Raptor burst 30 over 24 su; faster cycle pending.
- 0875: Raptor cycle 1.75 s (Aim .375, Reload 1.0).
- Q0319 answered (0876): upgrades start the ramp higher (added per hit).
- 0877: Bike mortar 90/3 s; Lancer hit every 0.75 s.
- 0878: Bike mortar 80 every 2 s, short Aim 0.125 s.
- 0879: Bike shell 640 su/s.
- 0880: Raptor missile 728 su/s.
- 0881: Bike/Raptor/Seeker movement numbers; Lancer thrust and radii pending.
- 0882: Lancer thrust 384/96, drag 1.5/s (320 su/s in 2 s).
- 0883: turning radii 160/112/72; Lancer split back to placeholder (0882 misread).
- 0884: Lancer Stop/Hold brake with omni only, no turning; 0882 coasting corrected.
- 0885: Lancer turn 240°/s, thrust 448/32, per-frame controls, optimal-path moves.
- 0886: all DragMovement units share Lancer pathing.
- 0887: pathing per locomotion type; vehicle turn waypoints (Q0320 part).
- 0888: two kinds of re-path (rejoin further ahead / full); lane shifts are deviations. Q0320 closed.
- 0889: Bike armour 0.
- 0890: light vehicle FullArmor written by area rule.
- 0891: light vehicle looks. Q0321 logged.
- 0892: rejoin point 2 grid units ahead (Q0321).
- 0893: Bike mortar front-side mount, handlebar screen.
- 0894: Lancer look details.
- 0895: Lancer wings confirmed; Warrior inspiration.
- 0896: Seeker machine gun look.
- 0897: Raptor box-of-tubes launcher.
- 0898: light vehicle costs.
- 0899: light vehicle build times (Seeker 5 s).
- 0900: armour upgrades +PointArmor only, FullArmor recalculated (58 files).
- 0901: light vehicle sight, attack upgrades.
- 0902: turret turn rates.
- 0903: Seeker Last Resort 250 over 64 su.
- 0904: Lancer HP 80.
- Session segment end: light vehicle numbers pass done; insights updated.
- Q0322 answered from docs (0905). Q0323, Q0324 logged.
- Q0323 answered (0906): Prayer-mobile own values, as built until its pass.
- Q0324 answered (0907): vehicles by width through one-tile gaps; Lancer 60 wide; clearance asked of Director.
- A0006 answered (0908): two sprite sets, 64 and 128 px.
- Q0325 answered from docs (0909). Q0326, Q0327 logged.
- Q0326 answered (0910): stuck = not advancing along plan; planner plans creeping turn.
- Q0328 acknowledged (0911). Q0329, Q0330 logged.
- Q0327 answered (0912): parking as written (A).
- Q0329 answered (0913): vehicles plan rejoin path by size.
- Q0330 answered (0914): walkers may sometimes dodge the Gunner.
- 0915: walkers plan rejoin too; reserve re-path trigger idea, Director's view asked.
- 0916: reserve trigger local detection fine (user); argues against event-driven re-path.
- 0917: pathfinding = true terrain + structures as player knows them (B).
- Q0331 answered (0918): way-back test (1.5× + 1 GU) as close-by limit.
- 2026-12-23 Q0332 answered (0919): hatch jams. User: with many Agents lock-ups are inevitable without pass-through; the 90° sidestep is the reasonable best effort; lock-ups beyond it accepted (player fixes). Stuck-Agents-make-way backstop dropped ("special mining behavior no"); slightly larger hatches may be considered, not planned. agent.md Hatch jams + Close patches updated.
- 2026-12-23 Non-treaded vehicle numbers pass started (Twister, Prayer-mobile, Shadebringer, Warden); user chose Shadebringer first. 0920: Shadebringer concept, lore (getaways, clandestine field ops), look (low, stealthy, 2+4 wheels, two cylindrical canisters on top, B-52-style covered cab, death explosion animation only).
- 2026-12-23 0921: Shadebringer movement: 240 su/s (halfway 192–288), 0.8 s up, 0.5 s stop, reverse 160 in 0.5 s, radius 128. New units.md section Non-treaded vehicle relationships. Open: trail drain per frame (user: parked = refresh 1 GU-worth per frame, 20/s both = 32 GU-worth; moving adds per distance), not written yet.
- 2026-12-23 0922: Refract cancels toggles confirmed by the user (was designer reading). Q0333 arrived (3/30 hatch layouts lock up), noted.
- 2026-12-23 0923: Shadebringer trail laid every frame; drain = per grid-unit-worth laid (refresh + distance), 12.5/s per toggle parked (25 both). Asked whether cheap; user raised from 10.
- 2026-12-23 Q0333 answered (0924): 3/30 hatch lock-ups accepted (oversaturating close patches; 3 Agents saturate; Tunnel can stand 2–3 GU away). Loose end: Agent income table uses old speed.
- 2026-12-23 0925: Agent income table recomputed at 3 GU/s (3 saturate to ~6 GU, 4 to ~12); user: update table, move on with units.
- 2026-12-23 0926: Shadebringer 104x60, 150 HP, PointArmor 1. User then asked about Seeker HP/cost (rethinking Seeker strength).
- 2026-12-23 0927: Seeker vs 2 Gunners arithmetic -> user: Seeker PointArmor 0, HP 100, cost 100 SC (+2 R); Raptor HP 125.
- 2026-12-23 0928: Seeker inside Gunner MinRange accepted (spread-out Gunners, range advantage, Cults upgrades).
- 2026-12-23 0929: Shadebringer sight 6, Tunnel Space 2 (both kept), sludge width 64 (smoke already 64).
- 2026-12-23 0930: Refract 4 s for every unit (cooldown 30 s), values moved to refract.md; sludge strength kept; Specter Refract key D->R (stale).
- 2026-12-23 0931: Shadebringer smoke 15 s (was 12).
- 2026-12-23 0932: Shadebringer 175 SC, 20 s; Vehicle Assembly list fixed (Bike 150/15 s). Shadebringer numbers pass DONE except per-level upgrade (Armored Chassis +1) and hotkeys.
- 2026-12-23 0933: Shadebringer refill 10/s and Armored Chassis +1 kept. Shadebringer DONE.
- 2026-12-23 0934: Twister movement: 240, radius 128, 1.0 s up, 0.5 s stop, reverse 192 in 0.5 s. Role question (A AA / B minelayer / C both) asked, not answered.
- 2026-12-23 0935: Twister role (AA vs fast aircraft; Raptor's arc/aim weak vs fast air), look (Wirbelwind-inspired turret, APC body), lore (GDO-sanctioned, private contractors). Q0334 arrived, noted.
- 2026-12-23 Twister: mines may be its primary job in practice (user); added to 0935 and twister.md > Role.
- 2026-12-23 0936: Twister gun 12 per shot / 0.625 s (19.2/s), alternating barrels look only; phase split designer proposal unconfirmed. Range 6 kept for now.
- 2026-12-23 0937: Twister phases Aim 0.125 / Firing 0.0625 / Cooldown = Reload 0.21875; turret 360°/s; range 6 kept.
- 2026-12-23 0938: Twister turret 240°/s (replaces 360 of 0937).
- 2026-12-23 0939: Twister 104x60, 175 HP, PointArmor 1.
- 2026-12-23 0940: Twister sight 6 kept, range 6 at start, Barrel Weapons +2.
- 2026-12-23 Twister Vehicle Plating +1 kept (0940 updated).
- 2026-12-23 0941: Twister Barrel Weapons +1 (replaces +2 of 0940).
- 2026-12-23 0942: Twister 150 SC + 1 Supply, 15 s, UC 3; Factory list fixed.
- 2026-12-24 0943: Twister mines: trigger 48 su, damage 300, Buy Mine 15 SC. Fuse (0.5 s) still open.
- 2026-12-24 0944: mine fuse 0.5 s kept (mines matter vs many units crossing; first sets it off, followers caught).
- 2026-12-24 0945: mine FullArmor by area rule (~5.4; 7.2 with Advanced Minelaying).
- 2026-12-24 0946: mine PointArmor 8 (FullArmor ~3.6; Adv. Minelaying 12); stock/purchase/laying kept. Twister numbers pass DONE.
- 2026-12-24 0947: mine HP 30.
- 2026-12-24 Q0334 answered (0948): A, pursuit stop-start accepted. Margin frame length (1/32 vs 1/16 s) still to ask.
- 2026-12-24 0949: pursuit margin = 1/16 s of top speed (Q0334 closed).
- 2026-12-24 0950: Prayer-mobile movement 240 (1 s), stop 0.5 s, reverse 210 (1 s), radius 112.
- 2026-12-24 0951: Prayer-mobile 88x52, 90 HP, PA 0.
- 2026-12-24 0952: Prayer-mobile look (rugged repurposed small ambulance, megaphone on top, driver + preacher = 2 Recruits), sight 6.
- 2026-12-24 0953: Inspire 15 s; all unit energy regen 0.75/s (Disciple, Prayer-mobile up from 0.5). Shrine per-Recruit open.
- 2026-12-24 0954: Shrine regen 0.75/Recruit; Suppress blocks ability casting; running effects open.
- 2026-12-24 0955: Suppress ends channels only; toggles, locks, Refract, timed effects continue.
- 2026-12-24 0956: Prayer-mobile 125 SC + 2 R kept, 5 s build.
- 2026-12-24 0957: Prayer-mobile remaining numbers kept. Prayer-mobile DONE.
- 2026-12-24 0958: Warden role (ranged fire support, heavy damage at moderate range), movement character, crew of 2; 'proton torpedoes' naming asked.
- 2026-12-24 0959: Warden top speed 160 (asymptote), hull 80°/s, turret 180°/s; drag/omni proposal pending.
- 2026-12-24 0960: Warden hull 90°/s (replaces 80).
- 2026-12-24 Warden torpedoes stay antimatter (look line fixed).
- 2026-12-24 0961: Warden thrust split 30% omni confirmed; drag 4/s still proposal.
- 2026-12-24 0962: Warden omni 20% (512/128), replaces 30%.
- 2026-12-24 0963: all hover units brake on Stop/Hold without turning round.
- 2026-12-24 0964: Warden 115 HP + 20 shields.
- 2026-12-24 0965: Warden 112x80 (doesn't fit 1-tile gaps), PA 0; shape asked.
- 2026-12-24 0966: Warden look (flat rounded-rect hover platform, forward cockpit with slit, raised 360 turret with shooter, big antimatter generator at turret back) and shape (rounded rectangle).
- 2026-12-24 Warden not fitting 1-tile gaps confirmed intended (0965 updated).
- 2026-12-24 0967: Warden drag 4/s accepted; movement complete. Torpedo proposal (150/48 su, 3 s, range 6 min 2, 384 su/s) pending.
- 2026-12-24 0968: Warden torpedo 100 / 48 su every 1.5 s.
- 2026-12-24 0969: Warden torpedo speed 728.
- 2026-12-24 0970: Warden torpedo phases Aim 0.25 / Firing 0.0625 / Cooldown 0.59375 / Reload 0.59375.
- 2026-12-24 Warden firing 0.125, cooldown/reload 0.5625 each (0970 corrected).
- 2026-12-24 0971: Warden MinRange 2.
- 2026-12-24 0972: Warden sight 7, Beacon 3 kept.
- 2026-12-24 0973: Warden 175 SC + 75 Alloys; Heavy Portal Lancer price fixed (175).
- 2026-12-24 0974: Warden 50 Alloys (replaces 75).
- 2026-12-24 0975: Lancer crystals only; overview Alloys wording clarified.
- 2026-12-24 0976: Warden build 20 s.
- 2026-12-24 0977: Warden range 6 and upgrades kept. Non-treaded vehicle pass DONE.
- 2026-12-24 0978: Warden torpedo upgrade +15 (replaces +10).
- 2026-12-24 0979: Subterranean Transport uses tracked pathing above ground. Treaded pass started.
- 2026-12-24 0980: treaded speed ordering (ArtRig=Bastion < Demolisher=Prospector < LaserB=ShieldB < SubT < HoH).
- 2026-12-24 0981: treaded top speeds 128/128/144/144/160/160/176/192. Spin rate scales with MaxSpeed: next, TrackWidth/turning.
- 2026-12-24 0982: Artillery Rig lore (classified military-grade, functional, mainstay of territorial defence) and look.
- 2026-12-24 0983: Artillery Rig 184x120. Q0335 arrived (noted).
- 2026-12-24 Artillery Rig legs don't enlarge footprint (0983 updated).
- 2026-12-24 0984: asked the Director for its tracked-vehicle pathfinding approach (user request).
- 2026-12-24 0985: treaded reverse = forward by default (Demolisher/Laser Battery to review); Rig reverse 128.
- 2026-12-24 0986: Artillery Rig movement (1.5 s up, 0.5 s stop, TW 90 → spin 163°/s).
- 2026-12-24 0987: TrackWidth = centre line to centre line (user's point).
- 2026-12-24 0988: Artillery Rig shell 750 over 96 su.
- 2026-12-24 0989: Artillery Rig 3 s cycle; 350 SC + 5 Supplies.
- 2026-12-24 0990: Rig cycle 4 s (replaces 3).
- 2026-12-24 0991: Rig phases 0.5/0.5/1.5/1.5.
- 2026-12-24 0992: Q0336 point 2: reversing player-only; Reverse order has its own backwards pathfinding. Point 1 pending.
- 2026-12-24 0993: centred blast = side-on; Rig 600 HP, PA 2.
- 2026-12-24 0994: Rig 500 HP (replaces 600).
- 2026-12-24 0995: Rig sight 8, +50/+1 upgrades, Reinforced Barrels kept, 30 s.
- 2026-12-24 0996: Rig turret 135, range/deploy kept, UC 6. Artillery Rig DONE.
- 2026-12-24 0997: Q0336 point 1 A, tracked pathfinding approach accepted.
- 2026-12-24 0998: Q0335 A accepted (two Agents may need ordering away).
- 2026-12-24 0999: Laser Battery lore (treaded pass, Syndicate first by user's choice).
- 2026-12-24 1000: Warden trapezoid 68 front / 84 back, 112 long.
- 2026-12-24 1001: Laser Battery look (Shadebringer cab, treads, fire-truck-ladder cannon).
- 2026-12-24 Laser Battery cannon within nose (1001 addendum).
- 2026-12-24 1002: Tunnel paths 1 square T1, wider (TBD, ≤2) at T2 towards outer walls, single file.
- 2026-12-24 1003: Q0338 D: vehicles scrape along obstacles, never back up.
- 2026-12-24 1004: Q0337 1A 2B 3A.
- 2026-12-24 1005: Q0337 point 2 changed to A (toggles off allowed); all as built.
- 2026-12-24 1006: tracked top speeds 160 min, Transport/HoH 192 (replaces 0981).
- 2026-12-24 1007: Q0339 B; Reverse = forward driving mirrored.
- 2026-12-24 1008: Laser Battery 128x80; Tunnel T2 path must exceed 80.
- 2026-12-24 1009: Laser Battery PA 1.
- 2026-12-24 1010: tracked turning law F adopted (k 3, Limit 3).
- 2026-12-24 1011: Laser Battery treads 16, TW 64 (spin ~143°/s).
- 2026-12-24 1012: Laser Battery reverse 160 (default kept).
- 2026-12-24 1013: Laser Battery accel 1.0 s, stop 0.5 s.
- 2026-12-24 1014: Laser Battery 250 HP.
- 2026-12-24 1015: Laser Battery range 5 mobile, 7 deployed (Relay reach 7).
- 2026-12-24 1016: Laser Battery mobile range 6.
- 2026-12-24 Laser Battery sight 7 kept (no entry; recorded in doc).
- 2026-12-24 1017: Laser Battery base damage 18 (10 charge).
- 2026-12-24 Laser Battery battery 100, 5/s, 1 s interval kept.
- 2026-12-24 1018: Laser Battery turret 120°/s.
- 2026-12-24 Laser Battery turret deployed 180 (1018 addendum).
- 2026-12-24 1019: Laser Battery arc 30 and phases kept.
- 2026-12-24 1020: Laser Battery deploy 1.5 s; 250 SC, 25 s.
- 2026-12-24 1021: Laser Weapons +3; all upgrade bonuses to be re-evaluated at the end.
- 2026-12-24 Laser Battery pass done; Prism collimator range idea noted for the Prism pass.
- 2026-12-24 1022: Bastion lore and look.
- 2026-12-24 1023: Bastion 160x120; occupant range compensation recalculated.
- 2026-12-24 1024: Bastion treads 24, TW 96 (~153°/s).
- 2026-12-24 1025: Bastion treads 30, TW 90 (~140°/s).
- 2026-12-24 1026: Bastion 160x108, TW 78 (~109°/s).
- 2026-12-24 1027: Bastion movement done.
- 2026-12-24 1028: Bastion PA 2.
- 2026-12-24 1029: Bastion 750 HP, PA 0.
- 2026-12-24 1030: Bastion detection 6, sight 6.
- 2026-12-24 1031: Bastion 1 Recruit + 400 SC; UC TBD.
- 2026-12-24 1032: Bastion UC 1, build 15 s. Bastion pass done (upgrades at the end).
- 2026-12-24 1033: Shield Battery lore.
- 2026-12-24 1034: Shield Battery look.
- 2026-12-24 Shield Battery antenna (1034 addendum).
- 2026-12-24 1035: Shield Battery 96x60.
- 2026-12-24 1036: Shield Battery treads 12, TW 48 (~191°/s). 1037: Q0340 answered from docs (A); 1032 verification corrected.
- 2026-12-24 1038: Shield Battery movement. Q0341 noted.
- 2026-12-24 1039: Q0341 B, running mirror goes on.
- 2026-12-24 1040: Shield Battery 150 HP + 20 Shields, PA 1.
- 2026-12-24 1041: Shield Battery sight 6, BC 3.
- 2026-12-24 Shield Battery energy values kept.
- 2026-12-24 1042: Overcharge +30 for 30 s.
- 2026-12-24 1043: Overcharge 25 s.
- 2026-12-24 1044: Stasis Shield range 6.
- 2026-12-24 1045: Stasis Shield 15 s.
- 2026-12-24 1046: Regeneration Field radius 7.
- 2026-12-24 1047: Shield Battery 100 SC + 100 Essence.
- 2026-12-24 1048: Shield Battery 20 s. Shield Battery pass done.

## 2026-12-24T23:59Z — Q0342: blocked turn's push in any direction (1049)
- Q0342 (blocking): the user, reviewing 1003 with the Director, wanted a turning vehicle against a wall pushed back off it. Presented options B (unbounded least push, any direction) and C (backward push capped at a quarter length); recommended B (push needed is naturally small: ~11.5 su Laser Battery, ~18 su Rig). User chose **B**.
- Docs: `systems/units.md > Collision Response` (paragraph replaced: least push in any direction; speed drops to nothing on any push; collision handling not driving; Reverse same; creeping turn counts on it, planned corners don't), `Tracked pathfinding approach` (planned turns touch nothing), `commands.md > Reverse`, `command_behaviors.md > Stuck`.
- Change entry: 1049 (replaces 1003's backward-drop and 1007's mirrored "never forwards").

## 2026-12-25T06:00Z — Q0343: wall push doesn't pull back (1050)
- Q0343 (non-blocking): as built, the Laser Battery ends parallel ~75 su from the wall (started 64), not 40 su as 1049's example/Verification said. User chose **A** (accept; reword). units.md example corrected with "Nothing pulls it back". Change entry 1050.

## 2026-12-25T06:20Z — Q0344: Agent DropOffReach 9 su (1051)
- Q0344 (non-blocking): a patch flush against the crystal hatch left a round Agent 8.49 su from it, beyond DropOffReach 8 — no delivery ever. Recommended B; user: "let's change it to 9". Agent DropOffReach 8 → 9 su at both the crystal and the Supplies hatch (designer reading: same corner with a flush Supply Delivery Station). agent.md, gathering.md (reach defaults per worker). Change entry 1051.

## 2026-12-25T06:41Z — Prospector: lore/look (1052), armour (1053)
- Lore: military-grade (like the Rig), closed shell packed with electronics that run the Outpost, no weapons, plain; valuable so well armoured, still expects escort. Look: clean metallic, a little rusty, small driver cockpit; shell opens up on deploying; Outpost low to the ground (new outpost.md > Look).
- Armour: "give both 2 armor" — Prospector PA 2 kept (FullArmor ~10.7 at the 64×48 placeholder), Outpost PA 1 → 2 (FullArmor ~128.7 by the area rule; stale "9" fixed).
- 2026-12-25T06:50Z — Prospector size 160 × 104 (user; was 64 × 48), FullArmor ~58.1 (1054).
- 2026-12-25T06:55Z — Prospector treads 16 su (user), TrackWidth 88, spin ~135°/s (1055).
- 2026-12-25T07:00Z — Prospector accel 106.7 (1.5 s), decel 320 (0.5 s), reverse 160 (designer proposal, accepted) (1056).
- 2026-12-25T07:05Z — Prospector MaxHP 300, PA 2 confirmed (user); a direct Rig hit kills it (1057).
- 2026-12-25T07:15Z — Prospector sight 6 kept, deploy 4 → 5 s (user) (1058). Also corrected in chat: the Rocketman missile is AoE (100 over 32 su): ~89 to a Prospector centred, ~4 hits kill.
- 2026-12-25T07:30Z — Prospector cost 300 → 200 SC + 8 Supplies, build 30 → 25 s (user); factory.md now lists the Supplies (1059).
- 2026-12-25T07:40Z — Prospector Unit Control 2 → 3, freed as soon as deploying starts (user, B) (1060). gdo/overview.md Unit Control exception; factory.md line.
- 2026-12-25T07:56Z — Subterranean Transport lore/look (most advanced Syndicate tech; leadership's getaway, stealthy travel to new territories; large treads above and underground, leading drill bit, infantry enter/exit at the back) (1061); can't reverse while burrowed, DrillUnit CanReverse above ground only (1062).
- 2026-12-25T08:11Z — Transport rear hatch (user C: board and leave at the rear; unload behind it; crowded stay aboard) (1063); burrow/surface: digs in where it stands, moves forward one own length while committed (1064; blocked-strip case pending).
- 2026-12-25T08:25Z — Transport burrow/surface clearance (user A): burrow needs drillable ground one length ahead, surface obstacles ignored; surface checks and reservation at the end spot one length ahead (1065).
- 2026-12-25T08:40Z — Transport 112 × 88, treads 24, TW 64, spin ~246°/s (user); Tier 2 path must be >88 (1066).
- 2026-12-25T08:50Z — Transport resized 128 × 88, treads 28, TW 60, spin ~149°/s (user; replaces 1066's 112 × 88 / 24) (1067).
- 2026-12-25T08:55Z — Transport treads 28 → 32 (user), TW 56, spin ~123°/s (1068).
- 2026-12-25T09:00Z — Transport accel 128 (1.5 s), decel 384 (0.5 s) (user); reverse 192 above ground (treaded default) (1069).
- 2026-12-25T09:10Z — Transport underground MaxSpeed 160 (user; was 56); undrillable tiles (Mountain, Water) block it underground (user) (1070). Asked: underground handling same as surface?
- 2026-12-25T09:15Z — Transport underground handling: same law F and rates (user A): 1.25 s / 0.42 s, spin ~102°/s at 160 (1071).
- 2026-12-25T09:20Z — Transport Burrow/Surface 3 → 2 s each (user); forward creep 64 su/s (1072).
- 2026-12-25T09:30Z — Transport 275 HP, PA 2 (user; were 300 / 3), FullArmor ~39.4 (1073).
- 2026-12-25T09:35Z — Transport sight 5, Tunnel Space 3, capacity 4 kept (user) (1074).
- 2026-12-25T09:45Z — Transport 200 SC kept, build 25 → 20 s (user); vehicle_assembly.md updated (1075).
- 2026-12-25T09:50Z — W: Reverse added to the Prospector's and the Transport's (above ground only) panels (designer recommendation, user accepted) (1076).
- 2026-12-25T10:20Z — A0007: raised barrels (>~30°) exempt from the 8 su overhang (user a); drawn over ground units/buildings they pass above; crossing barrels: either in front but consistent, no flicker (1077).
- 2026-12-25T10:35Z — A0008: Outpost ABAC (cab end B, rear C), 4 orientations via ghost rotation; Prospector turns to the facing, then deploys (user a) (1078).
- 2026-12-25T10:50Z — Q0345: two Agents at a flush patch jam in one corner; accepted (user A): the player places one in the far corner; once the patch runs out a third Agent is needed anyway (1079).
- 2026-12-25T10:55Z — Q0346 presented; user: handle it in the Demolisher pass (kept open).
- 2026-12-25T11:20Z — Hand of Heaven look (longer treaded vehicle like the Laser Battery, Cults rugged/scavenged, ballistic launcher like rugged Russian mobile launchers; not much armour), raises missile during long aim; parabolic missile with fixed 4 s flight (combat.md exception) (1080).
- 2026-12-25T11:35Z — Hand of Heaven arc 20° kept (user; aims mostly with the hull) (1081). Flight-time comparison corrected to settled stats (all < 1 s).
- 2026-12-25T11:45Z — Hand of Heaven flight time 4 → 3 s (user) (1082).
- 2026-12-25T11:55Z — Q0347: click on a raised barrel picks its vehicle only where no Silhouette is under the cursor (user C; fallback A if too costly) (1083).
- 2026-12-25T12:05Z — Hand of Heaven 128 × 80, treads 16, TW 64, spin ~172°/s (user) (1084).
- 2026-12-25T12:10Z — Hand of Heaven PointArmor 2 → 0 (user) (1085).
- 2026-12-25T12:20Z — Hand of Heaven MaxHP 200 → 240 (user) (1086).
- 2026-12-25T12:25Z — Hand of Heaven accel 192 (1.0 s), decel 384 (0.5 s), reverse 192 (designer proposal, accepted) (1087).
- 2026-12-25T12:45Z — Hand of Heaven Smite 150 over 48 su (user; was 600 / 96), density unchanged ~20.7; faster cycle requested (1088).
- 2026-12-25T12:55Z — Hand of Heaven Smite 200 (replaces 150), reload 6 → 4 s (user); cycle ~7.4 s with aim 3 s (1089).
- 2026-12-25T13:00Z — Hand of Heaven Range 14 → 11 (user) (1090).
- 2026-12-25T13:20Z — Hand of Heaven Smite 250, aim 2 s, cycle 5 s (fire 0.125, cooldown 0.25, reload 2.625: designer split) (user; replaces 1089's misread 4 s reload) (1091).
- 2026-12-25T13:35Z — Hand of Heaven MinRange 4 → 3 (user) (1092).
- 2026-12-25T13:55Z — Blight overlap: patches stack as layers, pick-up from every layer, double poison per area at the same rate (designer reading confirmed by user) (1093).
- 2026-12-25T14:05Z — Blight poison 3 HP/s → 3 HP every 0.75 s (4/s) (user) (1094).
- 2026-12-25T14:10Z — Blight patch radius kept at 96 su, own size (user) (1095).
- 2026-12-25T14:15Z — Blight partial last tick (user A): damage exactly proportional to Blight carried (1096).
- 2026-12-25T14:30Z — Hand of Heaven sight 7, cost 3 Recruits + 150 SC 30 s, Blight lifetime 12 s, +1 armour upgrade kept (user) (1097). Turret: faster than hull (180 or 240 offered).
- 2026-12-25T14:35Z — Hand of Heaven turret 180°/s (user) (1098).
- 2026-12-25T14:55Z — A0009: general concept, parts of buildings may inherit the terrain's texture/colour (mainly Cults); Garrison mound first; garrison.md Look added (1099).
- 2026-12-25T15:10Z — Q0348: burrowing/surfacing Transport is on its start/end spot for everything; forward creep art only (user D, designer's proposal) (1100).
- 2026-12-25T15:25Z — Hand of Heaven lore (help from the sky to the infantry; recovered pre-crystal-landing missile tech, retrofitted; fire support / siege) (1101). Pass done. Surfacing against a wall: refused, kept (user).
- 2026-12-25T15:45Z — Hand of Heaven 128 × 68 (user), treads 12 (user), TW 56, spin ~123°/s (replaces 1084) (1102).
- 2026-12-25T16:31Z — Demolisher lore/look (triangular tube on treads = the beam generator, energy source at back, side cockpit) (1103); general aiming rule: turret first then hull, track centre every frame, fire when any part of footprint on line of fire; hull aiming only when attacking; shot hit unchanged; Demolisher TurnAngle 0 (1104).
- 2026-12-25T16:55Z — Firing range along the line of fire (user): may fire when the line of fire meets the target within Range; approach and auto-targeting use the line to the centre; other 'as weapon Range' ranges and sight keep nearest point (designer reading) (1105).
- 2026-12-25T17:05Z — A0010: Transport rear door stays within 8 su open (user b): steep stairs if need be (1106).
- 2026-12-25T17:15Z — A0010 reconsidered: Transport lowered ramp may overhang ~23 su while loading/unloading (user a; replaces 1106) (1107).
- 2026-12-25T17:35Z — Demolisher 128 × 80 (user; Laser Battery's size) (1108); Bunker band now ~0 head-on: to raise.
- 2026-12-25T17:40Z — Demolisher treads 12 (user), TW 68, spin ~160°/s (1109).
- 2026-12-25T17:50Z — Demolisher accel 160 (1.0 s), decel 320 (0.5 s) (user), reverse 160 default (1110).
- 2026-12-25T18:05Z — Demolisher Range 8 → 9 (user: make up for its size); band 64 su head-on vs range-8 garrisons; Q0346 answered C (no stop-at-edge rule) (1111). Sight 8 < range 9: to raise.
- 2026-12-25T18:20Z — Demolisher range back to 8, sight 8 (user; replaces 1111); Bunker margin a dead heat head-on; Q0346 reopened (1112).
- 2026-12-25T18:35Z — Q0346 answered B: Demolisher (range 8) out-ranges range-8 garrisons only from a corner (~26 su band); positioning is the player's; no stop-at-edge rule (1113).
- 2026-12-25T18:50Z — Approach look-ahead (user: chase look-ahead helps slightly): vehicles start stopping for a non-receding target when it will be in Range within 1/16 s; Demolisher stops ~30 su inside (was ~50); chase unchanged (designer reading) (1114). Corrected the 40 su coast figure.
- 2026-12-25T19:00Z — Demolisher 250 HP, 20 shields, PA 0 (user) (1115).
- 2026-12-25T19:20Z — Lancer PointArmor 1 → 0 (user; the 1 was an undeliberated placeholder) (1116). Corrected: Last Resort doesn't kill a Lancer (≤ ~77 of 250).
- 2026-12-25T19:25Z — Raptor PointArmor 1 → 0 (user); no light vehicle has armour (1117).
- 2026-12-25T19:40Z — Demolisher beam: hit every 0.75 s, start 2, +2/hit, upgrades +2 (user); phases designer split; cap to confirm (1118).
- 2026-12-25T19:50Z — Demolisher ramp no cap (user) (1119).
- 2026-12-25T20:20Z — Transporter requires Relay Array + Fusion Core (user); Demolisher beacon 4 kept (1120). Pending: Shield Battery cabin must turn to face to cast (user) — turn rate asked.
- 2026-12-25T20:40Z — Shield Battery cabin is its cast source: turns 180°/s to face target before Overcharge/Stasis Shield (user; briefly 120); general: cast sources may have a turn rate (1121).
- 2026-12-25T21:00Z — Colonists building resource types (user): refineries/Egress/Robo/Bio SC; Heavy +Alloys, Star +Essence, Exophysics/Structural +Alloys, Relay/Fusion +Essence, Nav Spire +Alloys+Flux, Psionic Amp +Essence+Flux; amounts TBD (1122).
- 2026-12-25T21:15Z — Q0349 A: HoH keeps 240 HP; direct Rig shell ~225.5 leaves ~14.5 (arithmetic corrected for 128 × 68) (1123).
- 2026-12-25T21:40Z — Colonists building costs (1124): Egress/Robo/Bio settled 75/250/150; portal upgrades Heavy 100 Alloys, Star 100 Essence (user); rest provisional (designer proposal accepted): refineries 100/100/150 SC; tech 100+50 (Relay 75+50); Nav Spire 100+50A+50F; Psionic Amp 100+50E+75F.
- 2026-12-25T21:50Z — Bio Portal 150 → 100 SC (user: its Beacon takes a 50 SC Drone) (1125).
- 2026-12-25T22:00Z — Colonists unit resource types (user) (1126): Observer/Transporter +Essence, Demolisher +Alloys, Talon +Essence+Alloys, Psion Essence+Flux (no SC), Carrier Alloys+Flux (no SC); amounts next.
- 2026-12-25T22:10Z — Colonists unit cost amounts (designer proposal accepted, provisional) (1127): Observer 50+25E, Transporter 75+50E, Demolisher 175+75A, Talon 100+50E+25A, Psion 50E+150F, Carrier 250A+150F.
- 2026-12-25T22:20Z — Demolisher cost 100 SC + 150 Alloys, 25 s (user) (1128). Demolisher and treaded pass done.
- 2026-12-25T22:30Z — HoH build time 30 → 10 s (user) (1129).
- 2026-12-25T22:40Z — Subterranean Transport name confirmed (user) (1130).
- 2026-12-25T22:50Z — Tunnel Tier 2 path width 96 su (user) (1131).
- 2026-12-25T23:10Z — Tier 2+ Tunnels: infantry enter and exit in pairs (user); vehicles alone; Tier 1 single file (1132).
- 2026-12-25T23:20Z — Tunnel pairs general rule (user): two units abreast at Tier 2+ when widths ≤ 88 su (infantry, Bikes, mixed) (1133; extends 1132).
- 2026-12-25T23:35Z — Colonists level lines (user): L1 100 SC; L2 +100 building's resource (Essence at Fusion Core, Alloys at Exophysics/Structural Analyzer); L3 +100 Flux (1134). One-offs still placeholder.
- 2026-12-25T23:55Z — Colonists one-off research costs set one by one (user) (1135).
- 2026-12-26T00:05Z — Refineries convert 8 output/s (user; Flux Reactor 8 Flux/s from 4+4, option A); Field Catalysts → 10/s (1136).
- 2026-12-26T00:15Z — Refinery storage 100 in / 100 out; Flux Reactor 100 per input (user) (1137).
- 2026-12-26T00:20Z — Plasma Turret and Skysling Space Crystals only (user) (1138).
- 2026-12-26T00:30Z — Drone lore (primary automated economic unit for establishing crystal bases) and look (octahedral) (user) (1139).
- 2026-12-26T00:40Z — Drone: electrodes on octahedral base (mine and carry); unfolds into the Beacon (user) (1140).
- 2026-12-26T00:45Z — Octahedron is the common base frame of Drone/Observer/Transporter (user) (1141).
- 2026-12-26T00:55Z — Q0350 C: refined costs charged 1:1 as Space Crystals until refineries are designed (1142).
- 2026-12-26T01:05Z — Observer lore/look: same frame repurposed for flight, stealth, detection; antennas, cloaking field (user) (1143).
- 2026-12-26T01:15Z — Transporter lore/look: local (same map) unit relocation; octahedral frame with energy generator around it (user) (1144).
- 2026-12-26T01:30Z — Drone 30+10, sight 6; Observer 30+10; Transporter 50+10 (user) (1145).
- 2026-12-26T01:50Z — Drone handling per second (kept), corner-first diamond Silhouette (octahedron corner = nose), cost/time/beacon kept (1146).
- 2026-12-26T02:05Z — Observer: Drone's movement (flying), Drone's shape (36 diamond), 50 SC + 50 Essence, beacon 1 (user) (1147).
- 2026-12-26T02:20Z — Transporter: corner first (48 kept), 160 su/s with Drone floatiness, turn 360°/s, 50 SC + 100 Essence (user) (1148).
- 2026-12-26T02:30Z — Robo Portal machines done; summary entry for Director and Art Director (1149).
- 2026-12-26T03:00Z — Supply Chopper: 264 su/s (user; floatiness kept, designer reading); capacity 4 Unit Control (6 with Expanded Cargo Bay), any mix (user) (1150).
- 2026-12-26T03:15Z — Supply Chopper 120 × 120, SeparationRadius 128; squares up landing on Supply Tower / SDS (user) (1151).
- 2026-12-26T03:40Z — Supply Chopper 175 HP, PA 1 kept (FullArmor 25.15), sight 7, UC 2 kept, 100 SC / 10 s kept; free Chopper counts past the cap (B) (user) (1152).
- 2026-12-26T04:00Z — A0011 → c: Hand of Heaven drawn within 128 × 68; Silhouette unchanged; fit method is AD + user (1153).
- 2026-12-26T04:15Z — Q0351 → 1b (cast source returns to front at rest), 2c (target leaving range mid-turn makes the cast an order) (1154).
- 2026-12-26T04:30Z — Q0352 → a: corner-first Drone slowdown round non-gathering Drones accepted (1155).
- 2026-12-26T04:50Z — Supply Chopper renamed Pelican (user); lore (standard-issue workhorse, bought by licensed deployments or rented from sanctioned logistics services); look: rotors + thrusters (1156).
- 2026-12-26T05:00Z — Pelican renamed Skyhauler (user) (1157; replaces 1156's name).
- 2026-12-26T05:20Z — Skyhauler cargo look: Prospector/Rig slung underneath (drawn, Drawn Size exemption), rest in cargo bay; Prospector UC 3 → 4 so only one slung (user) (1158).
- 2026-12-26T05:40Z — Skyhauler boarding: lands on Prospector/Rig (Load flies to it; Enter: moves to a spot with room, hovers, vehicle drives under, lands — B + addition); others walk/drive into bay (user) (1159).
- 2026-12-26T05:50Z — Skyhauler look: rear ramp; contractor-style colouring like Raptor/Twister (user) (1160).
- 2026-12-26T06:00Z — Skyhauler ramp Drawn Size exemption (user); Skyhauler done, summary entry for Director and Art Director (1161).

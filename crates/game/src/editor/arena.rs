//! An Arena setup's screen (`AppScreen::ArenaSetup`; `core/arena.md > Setup`): the map editor's terrain tools on the
//! fight's blank ground, what each side starts with kept beside the ground in the document
//! ([`EditorDoc::arena_setup`]), and the sim showing the fight as set up (`Sim::preview`). The editor's systems run
//! on it as on the map editor's screen, those of maps only left out (`EditorAction::map_only`); leaving it tears the
//! editor down as leaving the map editor does (`super::close_editing`). Its own panels ([`layout`]) give each side
//! its faction and its research ([`research`]), a selected object its settings ([`object`]), and the fight its
//! choices ([`fight`]); Start starts the fight ([`start`]). After the fight, or during it, its Edit comes back to the
//! setup it started from ([`after`]). Setups are saved and loaded by name ([`file`]).

pub mod after;
pub mod fight;
pub mod file;
pub mod layout;
pub mod moving;
pub mod object;
pub mod placing;
pub mod preview;
pub mod research;
pub mod start;

use bevy::prelude::*;
use sc_sim::scenario::arena;
use sc_sim::{ArenaSide, ArenaStart, Faction, PlayerId, Scenario};

use self::fight::ArenaFight;
use self::file::ArenaDir;
use self::start::KeptArena;
use super::actions::Editor;
use super::doc::EditorDoc;
use super::objects::faction_name;
use super::state::EditorFiles;
use super::{EditorEntry, open_editing};
use crate::platform::ConfirmClose;

/// The faction each side has until the player picks one. Placeholder (not in the design: the design has the player
/// pick each side's).
const FIRST_FACTION: Faction = Faction::Gdo;

/// On entering an Arena setup's screen, sets the editor up (`super::open_editing`) on a new setup: the blank ground
/// (`arena::ground`) with two sides and nothing placed, side 1 the local player's, and the fight's default choices.
/// After a fight's Edit (`after::edit_fight`), on the setup the fight started from instead ([`KeptArena`]), as it was
/// left: its ground, what each side starts with, the fight's choices, its file and whether it had unsaved changes.
/// The files' list shows the setups' folder ([`ArenaDir`]), and the window's close asks the editor first
/// ([`ConfirmClose`]). Placeholder (Q0305): unsaved changes of a setup are guarded as a map's.
pub(crate) fn enter_arena(world: &mut World) {
    let revision = world.resource::<EditorEntry>().revision;
    let kept = (world.remove_resource::<after::EditKept>()).and_then(|_| world.get_resource::<KeptArena>().cloned());
    let (ground, start, fight, path, unsaved) = match kept {
        Some(kept) => (kept.ground, kept.start, kept.fight, kept.path, kept.unsaved),
        None => {
            let sides = vec![ArenaSide::new(FIRST_FACTION), ArenaSide::new(FIRST_FACTION)];
            (
                arena::ground(),
                ArenaStart { sides },
                ArenaFight::default(),
                None,
                false,
            )
        }
    };
    let scenario = Scenario::arena(ground, start.clone());
    let mut doc = EditorDoc::arena_setup(revision, scenario.map.clone(), start, path);
    if unsaved {
        doc.mark_unsaved();
    }
    open_editing(world, doc, scenario, PlayerId(1));
    world.insert_resource(fight);
    let dir = world.get_resource::<ArenaDir>().cloned().unwrap_or_default();
    world.insert_resource(EditorFiles::new(dir.0));
    world.insert_resource(ConfirmClose);
}

impl Editor<'_> {
    /// Gives `side` the faction `faction` (`core/arena.md > Setup`, Two sides), as one undo step. The side starts again
    /// with nothing placed and no research. Placeholder (Q0304): whether what a side has survives a change of its
    /// faction.
    pub(super) fn set_side_faction(&mut self, side: PlayerId, faction: Faction) {
        let index = usize::from(side.0).wrapping_sub(1);
        let Some(current) = self.doc.arena().and_then(|a| a.sides.get(index)) else {
            self.status.warn(format!("There is no side {}", side.0));
            return;
        };
        if current.faction == faction {
            return;
        }
        let cleared = !(current.objects.is_empty() && current.techs.is_empty());
        self.finish_gesture();
        self.doc
            .edit_arena(|start| start.sides[index] = ArenaSide::new(faction));
        let what = if cleared {
            ": its units, structures and research are cleared (Ctrl+Z brings them back)"
        } else {
            ""
        };
        self.status
            .info(format!("Side {} plays {}{what}", side.0, faction_name(faction)));
    }
}

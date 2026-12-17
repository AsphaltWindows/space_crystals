//! A side's research in an Arena setup (`core/arena.md > Setup`, Research per side): the rows of its faction's
//! research ([`research_rows`]), each a level line at a level or a one-off on or off, and the edits that set them.
//! An edit keeps each technology with the one it requires (`TechDef::requires`), so that a side's technologies always
//! pass the sim's check of a setup (`Scenario::validate`): setting a line's level gives its levels up to it and none
//! above, turning a technology on adds what it requires, and turning one off removes what requires it.

use std::collections::BTreeSet;

use sc_sim::{Faction, ObjectKind, PlayerId, ResearchLine, Tech};

use super::placing::side_index;
use crate::editor::actions::Editor;
use crate::editor::objects::faction_name;

/// A row of a side's research: a level line, at a level from 0 (none of its levels) to its last, or a one-off
/// technology (`TechDef::line` `None`), on or off.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ResearchRow {
    Line(ResearchLine),
    OneOff(Tech),
}

impl ResearchRow {
    /// The row of `tech`: its line's, or its own for a one-off.
    pub fn of(tech: Tech) -> Self {
        match tech.def().line {
            Some(line) => ResearchRow::Line(line),
            None => ResearchRow::OneOff(tech),
        }
    }

    /// Its name: a line's (`ResearchLine::name`), or a one-off's (`TechDef::name`).
    pub fn name(self) -> &'static str {
        match self {
            ResearchRow::Line(line) => line.name(),
            ResearchRow::OneOff(tech) => tech.def().name,
        }
    }

    /// Its technologies: a line's, level 1 first, or the one-off alone.
    pub fn techs(self) -> &'static [Tech] {
        match self {
            ResearchRow::Line(line) => line.techs(),
            ResearchRow::OneOff(tech) => tech.line_techs(),
        }
    }
}

/// The rows of a side of `faction`: the technologies its faction's structures research (`StructureDef::research`), in
/// `ObjectKind::ALL`'s order and each structure's research's, a line's row where the first of its levels comes.
pub fn research_rows(faction: Faction) -> Vec<ResearchRow> {
    let techs = (ObjectKind::ALL.iter().map(|kind| kind.def()))
        .filter(|def| def.faction == Some(faction))
        .filter_map(|def| def.structure.as_ref()?.research.as_ref())
        .flat_map(|research| research.techs.iter().copied());
    let mut rows = Vec::new();
    for row in techs.map(ResearchRow::of) {
        if !rows.contains(&row) {
            rows.push(row);
        }
    }
    rows
}

/// The level of `line` in `techs`: the highest of its levels there, 0 for none.
pub fn level(techs: &BTreeSet<Tech>, line: ResearchLine) -> u8 {
    (line.techs().iter().filter(|tech| techs.contains(tech)))
        .map(|tech| tech.def().level)
        .max()
        .unwrap_or(0)
}

/// Sets `line` at `level` in `techs`: its levels 1 to `level`, and none above, nor what requires those.
pub fn set_level(techs: &mut BTreeSet<Tech>, line: ResearchLine, level: u8) {
    for &tech in line.techs() {
        set_on(techs, tech, tech.def().level <= level);
    }
}

/// Turns `tech` on in `techs`, with what it requires (`TechDef::requires`, and what that requires), or off, with what
/// requires it.
pub fn set_on(techs: &mut BTreeSet<Tech>, tech: Tech, on: bool) {
    if on {
        techs.extend(required(tech));
    } else {
        techs.retain(|&other| !required(other).any(|t| t == tech));
    }
}

/// `tech` and what it requires, and what that requires, in turn. Bounded by the number of technologies, so that it
/// ends even on requirements that went round in a circle.
fn required(tech: Tech) -> impl Iterator<Item = Tech> {
    std::iter::successors(Some(tech), |tech| tech.def().requires).take(Tech::ALL.len())
}

impl Editor<'_> {
    /// Sets `line` at `level` for `side` (`core/arena.md > Setup`, Research per side), as one undo step: its levels 1
    /// to `level`, and none above ([`set_level`]).
    pub(in crate::editor) fn set_side_level(&mut self, side: PlayerId, line: ResearchLine, level: u8) {
        let done = self.edit_side_research(side, ResearchRow::Line(line), |techs| set_level(techs, line, level));
        if done {
            self.status
                .info(format!("Side {}: {} at level {level}", side.0, line.name()));
        }
    }

    /// Turns the one-off `tech` on for `side` (`core/arena.md > Setup`, Research per side), with what it requires, or
    /// off, with what requires it ([`set_on`]), as one undo step.
    pub(in crate::editor) fn toggle_side_tech(&mut self, side: PlayerId, tech: Tech) {
        let has = |editor: &Self| {
            let sides = editor.doc.arena().map(|a| a.sides.as_slice()).unwrap_or_default();
            sides.get(side_index(side)).is_some_and(|s| s.techs.contains(&tech))
        };
        let on = !has(self);
        if self.edit_side_research(side, ResearchRow::OneOff(tech), |techs| set_on(techs, tech, on)) {
            let state = if on { "on" } else { "off" };
            self.status
                .info(format!("Side {}: {} {state}", side.0, tech.def().name));
        }
    }

    /// Changes `side`'s technologies through `change`, as one undo step, if its faction researches `row` and `change`
    /// changes them. Whether it did.
    fn edit_side_research(
        &mut self,
        side: PlayerId,
        row: ResearchRow,
        change: impl FnOnce(&mut BTreeSet<Tech>),
    ) -> bool {
        let index = side_index(side);
        let Some(current) = self.doc.arena().and_then(|a| a.sides.get(index)) else {
            self.status.warn(format!("There is no side {}", side.0));
            return false;
        };
        if !research_rows(current.faction).contains(&row) {
            let faction = faction_name(current.faction);
            let what = row.name();
            self.status
                .warn(format!("Side {}'s faction, {faction}, doesn't research {what}", side.0));
            return false;
        }
        let mut techs = current.techs.clone();
        change(&mut techs);
        if techs == current.techs {
            return false;
        }
        self.finish_gesture();
        self.doc.edit_arena(|start| start.sides[index].techs = techs);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each faction's rows: not empty, no technology twice, each line's levels together and level 1 first (a line's
    /// row holds them all, `ResearchLine::techs`), and every technology its structures research among them.
    #[test]
    fn each_faction_has_its_research_once() {
        for &faction in Faction::ALL {
            let rows = research_rows(faction);
            assert!(!rows.is_empty(), "{faction:?}");
            let techs: Vec<Tech> = rows.iter().flat_map(|row| row.techs().iter().copied()).collect();
            let unique: BTreeSet<Tech> = techs.iter().copied().collect();
            assert_eq!(unique.len(), techs.len(), "{faction:?}: a technology twice in {rows:?}");
            for row in &rows {
                for (i, tech) in row.techs().iter().enumerate() {
                    let def = tech.def();
                    match row {
                        ResearchRow::Line(line) => {
                            assert_eq!((def.line, usize::from(def.level)), (Some(*line), i + 1), "{tech:?}");
                        }
                        ResearchRow::OneOff(_) => assert_eq!((def.line, def.level), (None, 0), "{tech:?}"),
                    }
                }
            }
            let researched = (ObjectKind::ALL.iter().map(|kind| kind.def()))
                .filter(|def| def.faction == Some(faction))
                .filter_map(|def| def.structure.as_ref()?.research.as_ref())
                .flat_map(|research| research.techs.iter().copied());
            for tech in researched {
                assert!(unique.contains(&tech), "{faction:?}: {tech:?} has no row");
            }
        }
    }

    /// A line's level N is its levels 1 to N, and none above; level 0 is none; its level is read back.
    #[test]
    fn a_level_is_the_levels_up_to_it() {
        let line = ResearchLine::LaserWeapons;
        let mut techs = BTreeSet::new();
        set_level(&mut techs, line, 2);
        assert_eq!(techs, line.techs()[..2].iter().copied().collect());
        assert_eq!(level(&techs, line), 2);
        set_level(&mut techs, line, 3);
        assert_eq!(techs, line.techs().iter().copied().collect());
        set_level(&mut techs, line, 1);
        assert_eq!(techs, line.techs()[..1].iter().copied().collect());
        set_level(&mut techs, line, 0);
        assert!(techs.is_empty());
        assert_eq!(level(&techs, line), 0);
    }

    /// Turning a technology on adds what it requires, and turning one off removes what requires it; other lines'
    /// and one-offs' stay.
    #[test]
    fn on_adds_what_it_requires_and_off_removes_what_requires_it() {
        let [l1, l2, l3] = [0, 1, 2].map(|i| ResearchLine::LaserWeapons.techs()[i]);
        let other = ResearchLine::FieldArmor.techs()[0];
        let mut techs = BTreeSet::from([other]);
        set_on(&mut techs, l3, true);
        assert_eq!(techs, BTreeSet::from([other, l1, l2, l3]));
        set_on(&mut techs, l2, false);
        assert_eq!(techs, BTreeSet::from([other, l1]));
        let one_off = (Tech::ALL.iter().copied())
            .find(|tech| tech.def().line.is_none())
            .unwrap();
        set_on(&mut techs, one_off, true);
        assert_eq!(techs, BTreeSet::from([other, l1, one_off]));
        set_on(&mut techs, one_off, false);
        assert_eq!(techs, BTreeSet::from([other, l1]));
    }
}

//! Map files: the `maps/` directory at the repository root, listing it, and loading and saving maps in the sim's
//! versioned JSON map format (`docs/architecture/sim-scenarios-and-tests-setup.md > Sim scenarios and tests > Map files`).
//! Beside them, saved Arena setups ([`ArenaSetup`]): the `arena/` directory at the repository root, listed as maps
//! are, and their own versioned JSON form.

use std::io::Write;
use std::path::{Path, PathBuf};

use sc_sim::{ArenaStart, MapDef, MapSettings};
use serde::{Deserialize, Serialize};

use super::arena::fight::ArenaFight;
use super::arena::layout::SIDES;
use crate::cli::load_map_file;

/// The largest map side: the sim's, which loading and validation enforce too.
pub use sc_sim::map::MAX_MAP_SIDE;
/// The shortest side the editor creates or resizes to (a placeholder, see its docs).
pub use sc_sim::scenario::MIN_MAP_SIDE;
/// The name of a new map. Placeholder (not in the design).
pub const NEW_MAP_NAME: &str = "untitled";
/// Size of the map the editor starts with when it has no file: the creation dialog's default
/// ([`MapSettings::default`]). Placeholder (not in the design): `core/map_editor.md > Map Creation` leaves the
/// size to the map maker.
pub const NEW_MAP_SIZE: (u32, u32) = (64, 48);

/// `maps/` at the repository root, where new maps are saved and the files panel looks.
pub fn default_maps_dir() -> PathBuf {
    at_root("maps")
}

/// `arena/` at the repository root, where Arena setups are saved and the setup's screen looks.
pub fn default_arena_dir() -> PathBuf {
    at_root("arena")
}

/// The directory `name` at the repository root.
fn at_root(name: &str) -> PathBuf {
    // The client crate lives in `crates/game`.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| PathBuf::from(name), |root| root.join(name))
}

/// The `.json` files in `dir`, sorted by name. A missing directory has none.
pub fn list_maps(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut maps: Vec<PathBuf> = entries
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json"))
        .collect();
    maps.sort();
    maps
}

/// Reads a map file. The map may still be invalid: check it with `MapDef::validate`.
pub fn load(path: &Path) -> Result<MapDef, String> {
    load_map_file(path)
}

/// Writes `map` as a pretty-printed map file, creating the directory if needed. Atomically (review finding,
/// [`write_atomically`]).
pub fn save(path: &Path, map: &MapDef) -> Result<(), String> {
    let mut json = serde_json::to_string_pretty(map).map_err(|e| format!("can't serialize the map: {e}"))?;
    json.push('\n');
    write_atomically(path, &json)
}

/// Writes `text` to `path`, creating the directory if needed. Atomically: the file is written and flushed to disk
/// under a temporary name next to `path` first ([`temp_path`]), then renamed over `path`, so a crash or a full disk
/// leaves the old file whole instead of a truncated one, and a reader finds the old file or the new one, never a
/// part. Map files and replays (`crate::replay`) are written so.
pub fn write_atomically(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    }
    let temp = temp_path(path);
    let written = std::fs::File::create(&temp)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temp, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&temp);
        format!("can't write {}: {e}", path.display())
    })
}

/// Where [`write_atomically`] writes before renaming: a hidden file next to `path` that [`list_maps`] doesn't list,
/// named after this process too, so that two processes writing the same file at once (two games recording to one
/// replay file, say) never write into each other's temporary file: the file is always one of theirs, whole.
pub fn temp_path(path: &Path) -> PathBuf {
    let name = path.file_name().map_or_else(|| "map".into(), |n| n.to_string_lossy());
    path.with_file_name(format!(".{name}.{}.saving", std::process::id()))
}

/// A file name for a map called `name`: lower case letters, digits, `-` and `_`.
pub fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('_') {
            slug.push('_');
        }
    }
    let slug = slug.trim_matches('_');
    if slug.is_empty() {
        NEW_MAP_NAME.into()
    } else {
        slug.into()
    }
}

/// Where a map called `name` that has no file yet is saved: `dir/<slug>.json`, numbered if that file exists.
pub fn path_for_new_map(dir: &Path, name: &str) -> PathBuf {
    let slug = slug(name);
    (1..)
        .map(|n| match n {
            1 => dir.join(format!("{slug}.json")),
            n => dir.join(format!("{slug}-{n}.json")),
        })
        .find(|p| !p.exists())
        .expect("some file name is free")
}

/// The map the editor starts with when it has no file: the creation dialog's default settings
/// ([`MapSettings::default`]) under the name `name` (or [`NEW_MAP_NAME`] if `name` is blank).
pub fn new_map(name: &str) -> MapDef {
    let name = if name.trim().is_empty() { NEW_MAP_NAME } else { name };
    MapSettings {
        name: name.into(),
        ..MapSettings::default()
    }
    .create()
    .expect("the default settings make a map")
}

/// `path` relative to the repository root when it lies inside it, for display.
pub fn display_path(path: &Path) -> String {
    let root = default_maps_dir();
    let root = root.parent().unwrap_or(Path::new(""));
    path.strip_prefix(root).unwrap_or(path).display().to_string()
}

/// The version of an Arena setup's file ([`save_arena`]). A file of another is refused.
pub const ARENA_FILE_VERSION: u32 = 1;

/// An Arena setup as its file holds it (`core/arena.md > After a fight`, Save and Load): the ground, what each side
/// starts with (`core/arena.md > Setup`, `core/arena.md > Vision and energy`) and the fight's choices
/// (`core/arena.md > The fight`). Its name is its ground's ([`MapDef::name`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaSetup {
    pub ground: MapDef,
    pub start: ArenaStart,
    pub fight: ArenaFight,
}

/// Reads an Arena setup's file. Refused: a file that can't be read, isn't JSON, is of another version than
/// [`ARENA_FILE_VERSION`] or doesn't hold a setup (each part in its own form: the ground as a map file holds a map),
/// or holds one the setup's screen can't show: other than two sides, or a side played it hasn't. The setup may still
/// have problems that keep its fight from starting (`Scenario::validate`), as a saved one may.
pub fn load_arena(path: &Path) -> Result<ArenaSetup, String> {
    let shown = display_path(path);
    let text = std::fs::read_to_string(path).map_err(|e| format!("can't read {shown}: {e}"))?;
    let not_a_setup = |e: serde_json::Error| format!("{shown} is not an Arena setup: {e}");
    let mut file: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).map_err(not_a_setup)?;
    match file.remove("version") {
        Some(version) if version == ARENA_FILE_VERSION => {}
        Some(version) => {
            return Err(format!(
                "{shown} is an Arena setup of version {version}: this build reads version {ARENA_FILE_VERSION}"
            ));
        }
        None => return Err(format!("{shown} is not an Arena setup: it has no version")),
    }
    let setup = ArenaSetup::deserialize(serde_json::Value::Object(file)).map_err(not_a_setup)?;
    let sides = setup.start.sides.len();
    if sides != SIDES.len() {
        return Err(format!("{shown} has {sides} sides: an Arena setup has {}", SIDES.len()));
    }
    if !SIDES.contains(&setup.fight.played) {
        return Err(format!("{shown} plays side {}, which it hasn't", setup.fight.played.0));
    }
    Ok(setup)
}

/// Writes `setup` as a pretty-printed Arena setup's file, its version first, creating the directory if needed.
/// Atomically ([`write_atomically`]).
pub fn save_arena(path: &Path, setup: &ArenaSetup) -> Result<(), String> {
    #[derive(Serialize)]
    struct File<'a> {
        version: u32,
        #[serde(flatten)]
        setup: &'a ArenaSetup,
    }
    let file = File {
        version: ARENA_FILE_VERSION,
        setup,
    };
    let mut json = serde_json::to_string_pretty(&file).map_err(|e| format!("can't serialize the setup: {e}"))?;
    json.push('\n');
    write_atomically(path, &json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_ai::CombatMode;
    use sc_sim::object::Rotation;
    use sc_sim::scenario::arena;
    use sc_sim::{ArenaObject, ArenaOccupant, ArenaSide, PlayerId, SpawnAt, Tech, TilePos, Vec2};
    use sc_sim::{Faction, MapType, ObjectKind, ScenarioProblem, Symmetry, scenarios};

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sc_editor_files_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn slugs_are_file_name_safe() {
        assert_eq!(slug("Dev Skirmish"), "dev_skirmish");
        assert_eq!(slug("  ../../etc/passwd "), "etc_passwd");
        assert_eq!(slug("a--b__c"), "a--b__c");
        assert_eq!(slug("???"), NEW_MAP_NAME);
    }

    #[test]
    fn new_maps_get_a_free_file_name_and_save_and_list() {
        let dir = temp_dir("new");
        assert!(list_maps(&dir).is_empty(), "a missing directory lists nothing");
        let path = path_for_new_map(&dir, "My Map");
        assert_eq!(path, dir.join("my_map.json"));
        let map = new_map("My Map");
        save(&path, &map).unwrap();
        assert_eq!(path_for_new_map(&dir, "My Map"), dir.join("my_map-2.json"));
        std::fs::write(dir.join("notes.txt"), "not a map").unwrap();
        assert_eq!(list_maps(&dir), vec![path.clone()]);
        assert_eq!(load(&path), Ok(map));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The map the editor starts with is the creation dialog's default: a 64x48 Skirmish Default map for two with
    /// 180 degree symmetry. Its Starting Layouts start empty, so all it lacks to be played is
    /// every faction's at each start: the GDO's, the Syndicate's, the Cults' and the Colonists'.
    #[test]
    fn a_new_map_has_the_default_settings() {
        let map = new_map(" ");
        assert_eq!(map.name, NEW_MAP_NAME);
        assert_eq!((map.terrain.width(), map.terrain.height()), NEW_MAP_SIZE);
        let defaults = MapSettings::default();
        assert_eq!(NEW_MAP_SIZE, (defaults.width, defaults.height));
        assert_eq!(
            (map.map_type, map.symmetry, map.slots.len()),
            (MapType::SkirmishDefault, Symmetry::Rotate180, 2)
        );
        let missing: Vec<_> = map
            .validate()
            .into_iter()
            .map(|p| match p {
                ScenarioProblem::LayoutMissing {
                    slot, faction, kind, ..
                } => (slot.0, faction, kind),
                other => panic!("{other}"),
            })
            .collect();
        let (dc, ef, plate) = (
            ObjectKind::DeploymentCenter,
            ObjectKind::ExtractionFacility,
            ObjectKind::ExtractionPlate,
        );
        let (node, portal, drone) = (ObjectKind::EgressNode, ObjectKind::RoboPortal, ObjectKind::Drone);
        let (tunnel, hideout, agent) = (ObjectKind::Tunnel, ObjectKind::Hideout, ObjectKind::Agent);
        let (hall, storage, recruit) = (ObjectKind::RecruitmentHall, ObjectKind::Storage, ObjectKind::Recruit);
        let (gdo, syndicate, cults, colonists) = (Faction::Gdo, Faction::Syndicate, Faction::Cults, Faction::Colonists);
        assert_eq!(
            missing,
            [
                (1, gdo, dc),
                (1, gdo, ef),
                (1, gdo, plate),
                (1, syndicate, tunnel),
                (1, syndicate, hideout),
                (1, syndicate, agent),
                (1, cults, hall),
                (1, cults, storage),
                (1, cults, recruit),
                (1, colonists, node),
                (1, colonists, portal),
                (1, colonists, drone),
                (2, gdo, dc),
                (2, gdo, ef),
                (2, gdo, plate),
                (2, syndicate, tunnel),
                (2, syndicate, hideout),
                (2, syndicate, agent),
                (2, cults, hall),
                (2, cults, storage),
                (2, cults, recruit),
                (2, colonists, node),
                (2, colonists, portal),
                (2, colonists, drone)
            ]
        );
    }

    /// Review finding: saving replaces the file whole or not at all, and leaves no temporary file.
    #[test]
    fn saving_is_atomic() {
        let dir = temp_dir("atomic");
        let path = dir.join("map.json");
        let first = scenarios::empty_map(20, 16);
        save(&path, &first).unwrap();
        let mut second = first.clone();
        second.description = "second".into();
        save(&path, &second).unwrap();
        assert_eq!(load(&path), Ok(second.clone()));
        assert!(!temp_path(&path).exists());
        assert_eq!(list_maps(&dir), vec![path.clone()]);

        // When the new file can't be written, the old one stays as it was.
        std::fs::create_dir_all(temp_path(&path).join("blocked")).unwrap();
        let mut third = second.clone();
        third.description = "third".into();
        let error = save(&path, &third).unwrap_err();
        assert!(error.contains("can't write"), "{error}");
        assert_eq!(load(&path), Ok(second));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_maps_directory_is_at_the_repository_root() {
        let dir = default_maps_dir();
        assert!(dir.ends_with("maps"));
        assert!(dir.parent().unwrap().join("Cargo.toml").is_file());
        assert_eq!(display_path(&dir.join("x.json")), "maps/x.json");
    }

    /// A GDO side with research, a Bunker holding a Peacekeeper with its energy set and a Rocketman facing north,
    /// against an empty Cults side, the player on side 2 against a holding AI.
    fn arena_setup() -> ArenaSetup {
        let mut gdo = ArenaSide::new(Faction::Gdo);
        gdo.techs = [Tech::MissileWeaponsL1].into();
        let mut bunker = ArenaObject::new(ObjectKind::Bunker, SpawnAt::Tile(TilePos::new(10, 12)));
        bunker.occupants = vec![ArenaOccupant {
            energy: Some(5),
            ..ArenaOccupant::new(ObjectKind::Peacekeeper)
        }];
        let mut rocketman = ArenaObject::new(ObjectKind::Rocketman, SpawnAt::Point(Vec2::new(900.0, 1100.0)));
        rocketman.facing = Rotation::R270;
        gdo.objects = vec![bunker, rocketman];
        let mut ground = arena::ground();
        ground.name = "Bunker test".into();
        ArenaSetup {
            ground,
            start: ArenaStart {
                sides: vec![gdo, ArenaSide::new(Faction::Cults)],
            },
            fight: ArenaFight {
                played: PlayerId(2),
                mode: CombatMode::Hold,
            },
        }
    }

    /// An Arena setup's file gives the setup back as it was saved, under its name, listed as maps are.
    #[test]
    fn an_arena_setup_round_trips_through_its_file() {
        let dir = temp_dir("arena");
        assert!(list_maps(&dir).is_empty(), "a missing directory lists nothing");
        let setup = arena_setup();
        let path = path_for_new_map(&dir, &setup.ground.name);
        assert_eq!(path, dir.join("bunker_test.json"));
        save_arena(&path, &setup).unwrap();
        assert_eq!(list_maps(&dir), vec![path.clone()]);
        assert_eq!(load_arena(&path), Ok(setup));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("{\n  \"version\": 1,"), "{text}");
        assert!(text.contains("\"mode\": \"Hold\""), "{text}");
        assert!(load(&path).is_err(), "not a map file");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A file of another version, not a setup, or with a setup the screen can't show, is refused, saying why.
    #[test]
    fn a_bad_arena_setup_is_refused() {
        let dir = temp_dir("arena_bad");
        let path = dir.join("bad.json");
        let refusal = |text: &str| {
            std::fs::write(&path, text).unwrap();
            load_arena(&path).unwrap_err()
        };
        save_arena(&path, &arena_setup()).unwrap();
        let good = std::fs::read_to_string(&path).unwrap();

        let error = refusal(&good.replacen("\"version\": 1", "\"version\": 2", 1));
        assert!(
            error.ends_with("is an Arena setup of version 2: this build reads version 1"),
            "{error}"
        );
        let error = refusal(&good.replacen("\"version\": 1,", "", 1));
        assert!(error.ends_with("is not an Arena setup: it has no version"), "{error}");
        let error = refusal("not json");
        assert!(error.contains("is not an Arena setup"), "{error}");
        let error = refusal(&good.replacen("\"Hold\"", "\"Charge\"", 1));
        assert!(
            error.contains("is not an Arena setup: unknown variant `Charge`"),
            "{error}"
        );

        let mut setup = arena_setup();
        setup.fight.played = PlayerId(3);
        save_arena(&path, &setup).unwrap();
        let error = load_arena(&path).unwrap_err();
        assert!(error.ends_with("plays side 3, which it hasn't"), "{error}");
        setup.start.sides.pop();
        save_arena(&path, &setup).unwrap();
        let error = load_arena(&path).unwrap_err();
        assert!(error.ends_with("has 1 sides: an Arena setup has 2"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_arena_directory_is_at_the_repository_root() {
        let dir = default_arena_dir();
        assert_eq!(dir, default_maps_dir().with_file_name("arena"));
        assert_eq!(display_path(&dir.join("x.json")), "arena/x.json");
    }
}

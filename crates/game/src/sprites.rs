//! The units' sprites (`docs/architecture/art-pipeline.md > In the client`): each kind's sheets and `sprite.json`,
//! loaded at startup from the sprites folder ([`SpritesPlugin`]), and a ground unit of a kind that has them drawn by
//! its parts in place of its placeholder shape ([`draw`]), in the client's own material ([`SpriteMaterial`]).
//!
//! A kind keeps its placeholder when its folder has no `sprite.json`, or one the client can't draw (another contract
//! version, a missing sheet, a part other than a `body`, or a `hull` and its `turret`), which a warning names.

mod draw;
mod format;
mod material;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use sc_sim::{ObjectKind, SU_PER_GU};

pub use draw::{SpriteAssets, SpriteDraw, SpritePart, SpriteRole, SpritedVisual, place_sprite_parts};
pub use format::{Animation, CONTRACT, PartFile, SpriteFile, frame_at, nearest_row, phase_of, turret_offset};
pub use material::{SpriteMaterial, SpriteParams};

/// Loads the sprites folder at startup and registers the sprites' material.
pub struct SpritesPlugin {
    /// The folder (`--sprites`); `None` for the game's, [`default_dir`].
    pub dir: Option<PathBuf>,
}

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        material::register(app);
        let (dir, given) = match &self.dir {
            Some(dir) => (dir.clone(), true),
            None => (default_dir(), false),
        };
        app.init_resource::<draw::SpriteAssets>()
            .insert_resource(SpriteSource { dir, given })
            .init_resource::<Sprites>()
            .add_systems(Startup, load_sprites);
    }
}

/// Where the sprites come from, and whether the command line gave it (a missing folder is then a warning).
#[derive(Resource, Clone, Debug)]
struct SpriteSource {
    dir: PathBuf,
    given: bool,
}

/// The game's sprites folder: `sprites/` in Bevy's asset folder (`crates/game/assets/` under cargo).
pub fn default_dir() -> PathBuf {
    bevy::asset::io::file::FileAssetReader::get_base_path().join("assets/sprites")
}

/// One kind's sprites: its `sprite.json`, a native pixel's size and each part's sheets, in the file's order.
#[derive(Clone, Debug)]
pub struct KindSprites {
    pub file: SpriteFile,
    /// A native pixel's size, su: `SU_PER_GU / px_per_gu`.
    pub su_per_px: f32,
    pub sheets: Vec<PartSheets>,
}

/// A part's two sheets.
#[derive(Clone, Debug)]
pub struct PartSheets {
    pub sheet: Handle<Image>,
    pub mask: Handle<Image>,
}

impl KindSprites {
    /// The index of the part named `name`.
    pub fn part(&self, name: &str) -> Option<usize> {
        self.file.parts.iter().position(|p| p.name == name)
    }

    /// Whether it has a turret part.
    pub fn has_turret(&self) -> bool {
        self.part("turret").is_some()
    }
}

/// Every kind's sprites, loaded at startup.
#[derive(Resource, Default, Clone, Debug)]
pub struct Sprites {
    pub by_kind: BTreeMap<ObjectKind, KindSprites>,
}

impl Sprites {
    /// The sprites of a unit of `kind`, if it has some.
    pub fn of(&self, kind: ObjectKind) -> Option<&KindSprites> {
        self.by_kind.get(&kind)
    }
}

fn load_sprites(source: Res<SpriteSource>, mut sprites: ResMut<Sprites>, mut images: ResMut<Assets<Image>>) {
    let Ok(entries) = std::fs::read_dir(&source.dir) else {
        if source.given {
            warn!("sprites: no folder {}", source.dir.display());
        }
        return;
    };
    let mut folders: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    folders.sort();
    for folder in folders {
        if !folder.join("sprite.json").is_file() {
            continue;
        }
        match load_kind(&folder, &mut images) {
            Ok((kind, loaded)) => {
                sprites.by_kind.insert(kind, loaded);
            }
            Err(why) => warn!("sprites: {}: {why}; its placeholder stays", folder.display()),
        }
    }
}

/// The `ObjectKind` whose snake-case name is `name` (`sprite.json`'s `kind`, its folder's name).
pub fn kind_named(name: &str) -> Option<ObjectKind> {
    ObjectKind::ALL
        .iter()
        .copied()
        .find(|kind| snake_case(&format!("{kind:?}")) == name)
}

fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Reads and checks `folder/sprite.json`, and loads its sheets.
pub fn read_file(folder: &Path) -> Result<(ObjectKind, SpriteFile), String> {
    let text = std::fs::read_to_string(folder.join("sprite.json")).map_err(|e| format!("sprite.json: {e}"))?;
    let file: SpriteFile = serde_json::from_str(&text).map_err(|e| format!("sprite.json: {e}"))?;
    if file.contract != CONTRACT {
        return Err(format!("contract {} (the client draws {CONTRACT})", file.contract));
    }
    let kind = kind_named(&file.kind).ok_or_else(|| format!("no kind {:?}", file.kind))?;
    let def = kind.def();
    if def.unit.is_none() || crate::object_render::flies(kind) {
        return Err("only ground units are drawn by their sprites yet".into());
    }
    let names: Vec<&str> = file.parts.iter().map(|p| p.name.as_str()).collect();
    if names != ["body"] && names != ["hull", "turret"] {
        return Err(format!(
            "parts {names:?}: the client draws a body, or a hull and its turret"
        ));
    }
    if file.px_per_gu == 0 {
        return Err("px_per_gu 0".into());
    }
    for part in &file.parts {
        let facings = part.facings.ok_or_else(|| format!("{}: no facings", part.name))?;
        if facings == 0 || part.rows != facings {
            return Err(format!("{}: {} rows for {facings} facings", part.name, part.rows));
        }
        if part.animation("idle").is_none() {
            return Err(format!("{}: no idle animation", part.name));
        }
        if part
            .animations
            .iter()
            .any(|a| a.frames == 0 || a.column + a.frames > part.columns)
        {
            return Err(format!("{}: an animation past its columns", part.name));
        }
    }
    Ok((kind, file))
}

fn load_kind(folder: &Path, images: &mut Assets<Image>) -> Result<(ObjectKind, KindSprites), String> {
    let (kind, file) = read_file(folder)?;
    let mut sheets = Vec::new();
    for part in &file.parts {
        let size = UVec2::new(part.cell[0] * part.columns, part.cell[1] * part.rows);
        let sheet = load_sheet(&folder.join(&part.sheet), true, size)?;
        let mut mask = load_sheet(&folder.join(&part.mask), false, size)?;
        clear_uncovered_tint(&sheet, &mut mask);
        sheets.push(PartSheets {
            sheet: images.add(sheet),
            mask: images.add(mask),
        });
    }
    let su_per_px = SU_PER_GU / file.px_per_gu as f32;
    Ok((
        kind,
        KindSprites {
            file,
            su_per_px,
            sheets,
        },
    ))
}

/// A sheet of `size` px: the colour sheet sRGB, its transparent pixels made black, so that a linear blend at an
/// opaque pixel's edge is a premultiplied colour (`sprite.wesl`); the mask linear data.
fn load_sheet(path: &Path, srgb: bool, size: UVec2) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut image = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        srgb,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    if image.size() != size {
        return Err(format!("{}: {} px, not {size}", path.display(), image.size()));
    }
    if srgb && let Some(data) = image.data.as_mut() {
        for pixel in data.as_chunks_mut::<4>().0.iter_mut().filter(|p| p[3] == 0) {
            pixel[..3].fill(0);
        }
    }
    Ok(image)
}

/// Clears the mask's red where the colour sheet is transparent: a pixel less than half covered may still have a
/// tinted share, which would tint the edge of its opaque neighbour (`sprite.wesl` divides the share by the sampled
/// alpha, as it does the colour).
fn clear_uncovered_tint(sheet: &Image, mask: &mut Image) {
    let (Some(colour), Some(marks)) = (sheet.data.as_ref(), mask.data.as_mut()) else {
        return;
    };
    for (pixel, marks) in colour.as_chunks::<4>().0.iter().zip(marks.as_chunks_mut::<4>().0) {
        if pixel[3] == 0 {
            marks[0] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kinds are named in snake case, as the render tool's folders are.
    #[test]
    fn a_folder_names_its_kind_in_snake_case() {
        assert_eq!(kind_named("raptor"), Some(ObjectKind::Raptor));
        assert_eq!(snake_case("CrystalPatch"), "crystal_patch");
        assert_eq!(kind_named("no_such_kind"), None);
    }

    /// The fixture's `sprite.json` reads, and a Raptor draws it: a hull and its turret at 4 facings, each pivot of
    /// the hull's at hand.
    #[test]
    fn the_fixture_s_sprite_json_reads() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprites/raptor");
        let (kind, file) = read_file(&folder).unwrap();
        assert_eq!(kind, ObjectKind::Raptor);
        assert_eq!(file.parts.len(), 2);
        let (hull, turret) = (&file.parts[0], &file.parts[1]);
        assert_eq!((hull.facings, turret.facings), (Some(4), Some(4)));
        assert!(hull.animation("move").is_some());
        for row in 0..hull.rows {
            for column in 0..hull.columns {
                assert!(hull.point("turret_pivot", row, column).is_some());
            }
        }
        let mut images = Assets::<Image>::default();
        let (_, sprites) = load_kind(&folder, &mut images).unwrap();
        assert_eq!(sprites.su_per_px, SU_PER_GU / 32.0);
        assert!(sprites.has_turret());
    }
}

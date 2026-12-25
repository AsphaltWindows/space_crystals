//! The units' sprites (`docs/architecture/art-pipeline.md > In the client`): each kind's sheets and `sprite.json`,
//! loaded at startup from the sprites folder ([`SpritesPlugin`]), and a ground unit of a kind that has them drawn by
//! its parts in place of its placeholder shape ([`draw`]), in the client's own material ([`SpriteMaterial`]).
//!
//! A kind keeps its placeholder when its folder has no `sprite.json`, or one the client can't draw (another contract
//! version, a missing sheet, a part other than a `body`, or a `hull` and its `turret`, an animation on an unknown
//! clock, or a walk on the stride's clock that doesn't fit the kind's stride), which a warning names.

mod draw;
mod format;
mod material;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use sc_sim::defs::MovementAttrs;
use sc_sim::{ObjectKind, SU_PER_GU};

pub use draw::{
    Muzzles, RaisedReach, RaisedReaches, SpriteAssets, SpriteDraw, SpritePart, SpriteRole, SpritedVisual,
    muzzle_offset, place_sprite_parts,
};
pub use format::{
    Animation, CONTRACT, Clock, Layer, PartFile, SpriteFile, frame_at, mix, nearest_row, phase_of, pick, stride_frame,
    turret_offset,
};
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
            .init_resource::<RaisedReaches>()
            .insert_resource(SpriteSource { dir, given })
            .init_resource::<Sprites>()
            .add_systems(Startup, load_sprites)
            .add_systems(Update, draw::refresh_ground_tiles.in_set(crate::ClientSystems::Present));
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

/// A part's sheets: its colour and mask, its ground layer when it has `Terrain` surfaces, and its colour sheet's
/// opacity when an animation draws it raised, for the clicks on its pixels ([`RaisedReach`]).
#[derive(Clone, Debug)]
pub struct PartSheets {
    pub sheet: Handle<Image>,
    pub mask: Handle<Image>,
    pub ground: Option<Handle<Image>>,
    pub opacity: Option<Arc<Opacity>>,
}

/// Which pixels of a sheet are opaque, a bit each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opacity {
    width: u32,
    height: u32,
    bits: Vec<u64>,
}

impl Opacity {
    /// The opaque pixels of an RGBA8 `image`: those with an alpha above 0.
    pub fn of(image: &Image) -> Self {
        let (width, height) = (image.width(), image.height());
        let mut bits = vec![0u64; (width as usize * height as usize).div_ceil(64)];
        let data = image.data.as_deref().unwrap_or_default();
        for (i, pixel) in data.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 0 {
                bits[i / 64] |= 1 << (i % 64);
            }
        }
        Self { width, height, bits }
    }

    /// Whether the pixel at column `x` and row `y` is opaque; none outside the sheet is.
    pub fn opaque(&self, x: u32, y: u32) -> bool {
        let i = y as usize * self.width as usize + x as usize;
        x < self.width && y < self.height && self.bits[i / 64] & (1 << (i % 64)) != 0
    }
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
    /// Each refused folder's warning, in the folders' order.
    pub refused: Vec<String>,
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
            Err(why) => {
                let warning = format!("sprites: {}: {why}; its placeholder stays", folder.display());
                warn!("{warning}");
                sprites.refused.push(warning);
            }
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
    parse_file(&text)
}

/// Reads and checks the text of a `sprite.json`.
fn parse_file(text: &str) -> Result<(ObjectKind, SpriteFile), String> {
    let file: SpriteFile = serde_json::from_str(text).map_err(|e| format!("sprite.json: {e}"))?;
    if file.contract != CONTRACT {
        return Err(format!("contract {} (the client draws {CONTRACT})", file.contract));
    }
    let kind = kind_named(&file.kind).ok_or_else(|| format!("no kind {:?}", file.kind))?;
    let def = kind.def();
    if def.unit.is_none() || crate::object_render::flies(kind) {
        return Err("only ground units are drawn by their sprites yet".into());
    }
    // Beside its body, or its hull and turret, a unit may have parts of its own in a drawing layer (a lowered ramp).
    let core = |p: &&PartFile| {
        matches!(p.name.as_str(), "body" | "hull" | "turret") || p.animations.iter().all(|a| a.layer.is_none())
    };
    let names: Vec<&str> = file.parts.iter().filter(core).map(|p| p.name.as_str()).collect();
    if names != ["body"] && names != ["hull", "turret"] {
        let all: Vec<&str> = file.parts.iter().map(|p| p.name.as_str()).collect();
        return Err(format!(
            "parts {all:?}: the client draws a body, or a hull and its turret, and parts in a drawing layer"
        ));
    }
    if file.px_per_gu == 0 {
        return Err("px_per_gu 0".into());
    }
    if file.parts.iter().any(|p| p.ground.is_some()) && !file.terrain_grey.is_some_and(|g| g > 0.0) {
        return Err("a ground layer without a terrain_grey above 0".into());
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
        for walk in part.animations.iter().filter(|a| a.clock == Clock::Stride) {
            let Some(parts) = stride_parts(kind) else {
                return Err(format!(
                    "{}: {} on the stride clock, for a kind with no stride",
                    part.name, walk.name
                ));
            };
            if walk.frames % parts != 0 {
                return Err(format!(
                    "{}: {} on the stride clock has {} frames, not a multiple of the {parts} parts of its StridePattern",
                    part.name, walk.name, walk.frames
                ));
            }
        }
    }
    Ok((kind, file))
}

/// The number of parts of `kind`'s StridePattern, if it walks by a stride (`systems/units.md > StrideMovement`): a
/// walk on the stride's clock has a multiple of it as its frame count
/// (`artifacts/director/art/contract.md > The model's names`).
fn stride_parts(kind: ObjectKind) -> Option<u32> {
    match kind.def().unit.as_ref()?.movement {
        MovementAttrs::Stride { stride_pattern, .. } => Some(stride_pattern.shares().len() as u32).filter(|&n| n > 0),
        _ => None,
    }
}

fn load_kind(folder: &Path, images: &mut Assets<Image>) -> Result<(ObjectKind, KindSprites), String> {
    let (kind, file) = read_file(folder)?;
    let mut sheets = Vec::new();
    for part in &file.parts {
        let size = UVec2::new(part.cell[0] * part.columns, part.cell[1] * part.rows);
        let sheet = load_sheet(&folder.join(&part.sheet), true, size)?;
        let mut mask = load_sheet(&folder.join(&part.mask), false, size)?;
        clear_uncovered_tint(&sheet, &mut mask);
        let ground = match &part.ground {
            Some(name) => {
                let mut ground = load_sheet(&folder.join(name), false, size)?;
                clear_uncovered_ground(&sheet, &mut ground);
                Some(images.add(ground))
            }
            None => None,
        };
        let raised = part.animations.iter().any(|a| a.layer == Some(Layer::Raised));
        let opacity = raised.then(|| Arc::new(Opacity::of(&sheet)));
        sheets.push(PartSheets {
            sheet: images.add(sheet),
            mask: images.add(mask),
            ground,
            opacity,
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

/// Clears the mask's red and blue where the colour sheet is transparent: a pixel less than half covered may still
/// have a tinted or glowing share, which would colour the edge of its opaque neighbour (`sprite.wesl` divides the
/// shares by the sampled alpha, as it does the colour).
fn clear_uncovered_tint(sheet: &Image, mask: &mut Image) {
    let (Some(colour), Some(marks)) = (sheet.data.as_ref(), mask.data.as_mut()) else {
        return;
    };
    for (pixel, marks) in colour.as_chunks::<4>().0.iter().zip(marks.as_chunks_mut::<4>().0) {
        if pixel[3] == 0 {
            marks[0] = 0;
            marks[2] = 0;
        }
    }
}

/// Clears the ground layer where the colour sheet is transparent, as [`clear_uncovered_tint`] does the mask's shares:
/// `sprite.wesl` divides its share and lift by the sampled alpha.
fn clear_uncovered_ground(sheet: &Image, ground: &mut Image) {
    let (Some(colour), Some(layer)) = (sheet.data.as_ref(), ground.data.as_mut()) else {
        return;
    };
    for (pixel, texel) in colour.as_chunks::<4>().0.iter().zip(layer.as_chunks_mut::<4>().0) {
        if pixel[3] == 0 {
            texel.fill(0);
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
        assert_eq!(sprites.su_per_px, SU_PER_GU / 64.0);
        assert!(sprites.has_turret());
    }

    /// A Rifle Legionnaire's walk on the stride's clock, with `frames` frames.
    fn walker_file(frames: u32) -> String {
        format!(
            r#"{{"contract": 1, "kind": "rifle_legionnaire", "class": "infantry", "team_grey": 0.5, "px_per_gu": 64,
            "parts": [{{"name": "body", "sheet": "body.png", "mask": "body.mask.png", "cell": [8, 8],
            "anchor": [4, 4], "rows": 4, "columns": {columns}, "facings": 4, "animations": [
            {{"name": "idle", "column": 0, "frames": 1, "fps": 8, "loop": true}},
            {{"name": "move", "column": 1, "frames": {frames}, "fps": 8, "loop": true, "clock": "stride"}}]}}]}}"#,
            columns = frames + 1
        )
    }

    /// A walk on the stride's clock is drawn when its frame count is a multiple of its kind's StridePattern's parts
    /// (a Rifle Legionnaire's has 4), and refused otherwise; so is one for a kind that walks by no stride.
    #[test]
    fn a_walk_on_the_stride_s_clock_fits_the_kind_s_stride() {
        assert_eq!(stride_parts(ObjectKind::RifleLegionnaire), Some(4));
        assert_eq!(stride_parts(ObjectKind::Raptor), None);
        for frames in [4, 8] {
            let (_, file) = parse_file(&walker_file(frames)).unwrap();
            assert_eq!(file.parts[0].animation("move").unwrap().clock, Clock::Stride);
        }
        for frames in [2, 3, 6] {
            let why = parse_file(&walker_file(frames)).unwrap_err();
            assert!(
                why.contains(&format!("{frames} frames")) && why.contains("4 parts"),
                "{why}"
            );
        }
        let raptor = walker_file(4).replace("rifle_legionnaire", "raptor");
        let why = parse_file(&raptor).unwrap_err();
        assert!(why.contains("no stride"), "{why}");
    }

    /// An animation on a clock the client doesn't know is refused.
    #[test]
    fn an_unknown_clock_is_refused() {
        let why = parse_file(&walker_file(4).replace(r#""stride""#, r#""tide""#)).unwrap_err();
        assert!(why.starts_with("sprite.json:") && why.contains("tide"), "{why}");
    }
}

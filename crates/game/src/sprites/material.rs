//! The sprites' 2D material ([`SpriteMaterial`], `sprite.wesl`): a part's cell drawn crisp at any scale, its owner's
//! surfaces tinted, or its ground shadow. The shadows darken the ground once wherever they meet, a unit's parts' and
//! different units' alike (`artifacts/director/art/contract.md > The sprites`): every shadow is drawn at the shadows'
//! layer's one depth, writes it, and refuses a pixel whose depth isn't strictly behind its own ([`specialize_depth`]),
//! so the first shadow to reach a pixel takes it and any other leaves it.
//!
//! A part with a ground layer shows the map's ground in its `Terrain` surfaces (`core/art_direction.md > Parts that
//! inherit the terrain`; `artifacts/director/art/contract.md > The sprites`): each such pixel takes the colour of the
//! tile under its ground point (the pixel moved down the screen by its lift, then down by the height its visual
//! stands at, which the part's [`MeshTag`] holds: [`standing_tag`]), from the map's tile colours
//! ([`crate::map_render::ground_tiles`]), shaded by the pixel's grey ([`ground_point`] and `part_colour` are the
//! shader's CPU counterparts).

use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin};
use sc_sim::SU_PER_GU;

use crate::coords::DrawLayer;

/// A sprite part's look: its colour sheet tinted by its owner's colour and its `Terrain` surfaces showing the ground,
/// or its mask's ground shadow.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(SpriteKey)]
pub struct SpriteMaterial {
    #[uniform(0)]
    pub params: SpriteParams,
    #[texture(1)]
    #[sampler(2)]
    pub sheet: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub mask: Handle<Image>,
    /// The part's ground layer, if it has one.
    #[texture(5)]
    #[sampler(6)]
    pub ground: Option<Handle<Image>>,
    /// The map's tile colours, for a part with a ground layer.
    #[texture(7)]
    pub tiles: Option<Handle<Image>>,
}

/// The material's values, as the shader reads them.
#[derive(ShaderType, Copy, Clone, Debug, PartialEq)]
pub struct SpriteParams {
    /// The owner's colour, linear.
    pub team: Vec4,
    /// The linear grey the owner's surfaces were rendered in (`sprite.json`'s `team_grey`).
    pub team_grey: f32,
    /// The shadow's opacity.
    pub shadow_alpha: f32,
    /// 1 to draw the mask's ground shadow, 0 the colour sheet.
    pub shadow: u32,
    /// A shadow's z, the shadows' layer's ([`DrawLayer::Shadows`]): every shadow's depth.
    pub layer_z: f32,
    /// 1 to draw the ground into the `Terrain` surfaces, 0 for a part without a ground layer.
    pub ground: u32,
    /// The linear grey the `Terrain` surfaces were rendered in (`sprite.json`'s `terrain_grey`).
    pub terrain_grey: f32,
    /// A native pixel's size, su: a lift's length in the part's mesh.
    pub su_per_px: f32,
    /// A tile's side, su.
    pub tile_su: f32,
}

/// What a part with a ground layer is tagged with ([`MeshTag`]): how far up the screen its visual is drawn by the
/// height it stands at, su (`crate::coords::lift`), as `f32` bits.
pub fn standing_tag(standing: f32) -> MeshTag {
    MeshTag::new(standing.to_bits())
}

/// The ground's values of a part without a ground layer.
const NO_GROUND: SpriteParams = SpriteParams {
    team: Vec4::ONE,
    team_grey: 1.0,
    shadow_alpha: 0.0,
    shadow: 0,
    layer_z: 0.0,
    ground: 0,
    terrain_grey: 1.0,
    su_per_px: 1.0,
    tile_su: SU_PER_GU,
};

/// What a sprite's pipeline is specialized by: whether it draws a shadow ([`specialize_depth`]).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpriteKey {
    shadow: bool,
}

impl From<&SpriteMaterial> for SpriteKey {
    fn from(material: &SpriteMaterial) -> Self {
        SpriteKey {
            shadow: material.is_shadow(),
        }
    }
}

impl SpriteMaterial {
    /// A part's colour, its owner's surfaces in `team`.
    pub fn colour(sheet: Handle<Image>, mask: Handle<Image>, team: Color, team_grey: f32) -> Self {
        let team = team.to_linear();
        Self {
            params: SpriteParams {
                team: Vec4::new(team.red, team.green, team.blue, 1.0),
                team_grey: team_grey.max(1e-3),
                shadow_alpha: 0.0,
                shadow: 0,
                layer_z: 0.0,
                ..NO_GROUND
            },
            sheet,
            mask,
            ground: None,
            tiles: None,
        }
    }

    /// This part's colour with its `Terrain` surfaces showing the map's ground: its ground layer `ground`, the map's
    /// tile colours `tiles` ([`crate::map_render::ground_tiles`]), the grey `terrain_grey` the surfaces were
    /// rendered in, and a native pixel's size `su_per_px`.
    pub fn with_ground(
        mut self,
        ground: Handle<Image>,
        tiles: Option<Handle<Image>>,
        terrain_grey: f32,
        su_per_px: f32,
    ) -> Self {
        self.params.ground = 1;
        self.params.terrain_grey = terrain_grey.max(1e-3);
        self.params.su_per_px = su_per_px;
        self.ground = Some(ground);
        self.tiles = tiles;
        self
    }

    /// A part's ground shadow, `alpha` opaque.
    pub fn shadow(sheet: Handle<Image>, mask: Handle<Image>, alpha: f32) -> Self {
        Self {
            params: SpriteParams {
                team: Vec4::ONE,
                team_grey: 1.0,
                shadow_alpha: alpha,
                shadow: 1,
                layer_z: DrawLayer::Shadows.base_z(),
                ..NO_GROUND
            },
            sheet,
            mask,
            ground: None,
            tiles: None,
        }
    }

    /// Whether it draws a shadow.
    pub fn is_shadow(&self) -> bool {
        self.params.shadow != 0
    }
}

impl Material2d for SpriteMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(AssetPath::from_path_buf(embedded_path!("sprite.wesl")).with_source("embedded"))
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        specialize_depth(descriptor, key.bind_group_data);
        Ok(())
    }
}

/// The depth set-up of a pipeline keyed `key`: a shadow's writes its depth, and draws only where the depth there is
/// strictly behind it (the 2D camera's depth grows toward it; module docs); a part's keeps the 2D pass's.
fn specialize_depth(descriptor: &mut RenderPipelineDescriptor, key: SpriteKey) {
    if let Some(depth) = descriptor.depth_stencil.as_mut().filter(|_| key.shadow) {
        depth.depth_write_enabled = Some(true);
        depth.depth_compare = Some(CompareFunction::Greater);
    }
}

/// Registers the material: drawn by the render plugins where they are, a plain asset in a headless app.
pub(super) fn register(app: &mut App) {
    if app.get_sub_app(RenderApp).is_some() {
        embedded_asset!(app, "sprite.wesl");
        app.add_plugins(Material2dPlugin::<SpriteMaterial>::default());
    } else {
        app.init_asset::<SpriteMaterial>();
    }
}

/// The glow surfaces' colour on the colour sheet, linear (`artifacts/director/art/contract.md > The sprites`).
#[cfg(test)]
const GLOW_SHEET: Vec3 = Vec3::ONE;

/// `sprite.wesl`'s `part_colour`, which it must agree with: the colour of an opaque pixel of a part, from its straight
/// linear sheet colour `rgb`, its mask's shares of owner's surfaces `share` and of glow `glow`, its owner's linear
/// colour `team` and the grey `team_grey` the owner's surfaces were rendered in, and `terrain`: the ground's linear
/// colour under the pixel over the grey the `Terrain` surfaces were rendered in, and its `Terrain` share in `w`
/// ([`NO_TERRAIN`] for a part without a ground layer, which leaves the colour exactly as it is without it).
#[cfg(test)]
fn part_colour_on(rgb: Vec3, share: f32, glow: f32, team: Vec3, team_grey: f32, terrain: Vec4) -> Vec3 {
    // WGSL's `mix`.
    let mix = |a: Vec3, b: Vec3, t: f32| a * (1.0 - t) + b * t;
    let rest = (1.0 - glow).max(1e-4);
    let beside = ((rgb - glow * GLOW_SHEET) / rest).clamp(Vec3::ZERO, Vec3::ONE);
    let tint = mix(Vec3::ONE, team / team_grey, (share / rest).clamp(0.0, 1.0))
        + (terrain.w / rest).clamp(0.0, 1.0) * (terrain.truncate() - Vec3::ONE);
    mix(beside * tint, team, glow)
}

/// A pixel's `terrain` in [`part_colour_on`] when it has no `Terrain` share.
#[cfg(test)]
const NO_TERRAIN: Vec4 = Vec4::new(1.0, 1.0, 1.0, 0.0);

/// [`part_colour_on`] for a part without a ground layer.
#[cfg(test)]
fn part_colour(rgb: Vec3, share: f32, glow: f32, team: Vec3, team_grey: f32) -> Vec3 {
    part_colour_on(rgb, share, glow, team, team_grey, NO_TERRAIN)
}

/// `sprite.wesl`'s ground point, which it must agree with: the sim ground position under a `Terrain` pixel drawn at
/// `drawn` (Bevy world, its visual unscaled), `lift` native px above its ground point, a native pixel `su_per_px` su,
/// its visual drawn `standing` su up the screen by the height it stands at ([`standing_tag`]).
#[cfg(test)]
fn ground_point(drawn: Vec2, lift: f32, su_per_px: f32, standing: f32) -> Vec2 {
    let at = drawn - Vec2::new(0.0, lift * su_per_px);
    Vec2::new(at.x, standing - at.y)
}

/// `sprite.wesl`'s tile colour, which it must agree with: the texel of `tiles` ([`crate::map_render::ground_tiles`])
/// of the tile holding the ground position `ground`, the nearest edge tile off the map, linear.
#[cfg(test)]
fn tile_colour(tiles: &Image, ground: Vec2) -> Vec3 {
    let size = tiles.size().as_ivec2();
    let tile = (ground / SU_PER_GU).floor().as_ivec2().clamp(IVec2::ZERO, size - 1);
    let data = tiles.data.as_ref().expect("the tiles' data");
    let at = 4 * (tile.y * size.x + tile.x) as usize;
    let c = Color::srgb_u8(data[at], data[at + 1], data[at + 2]).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}

#[cfg(test)]
mod tests {
    use bevy::render::render_resource::{DepthBiasState, DepthStencilState, StencilState, TextureFormat};

    use super::*;

    /// Player 2's red (`crate::object_render`), linear.
    fn red() -> Vec3 {
        let red = Color::srgb(0.80, 0.25, 0.19).to_linear();
        Vec3::new(red.red, red.green, red.blue)
    }

    /// A pixel all glow is its owner's colour exactly, whatever the sheet holds there.
    #[test]
    fn a_pixel_all_glow_is_its_owner_s_colour() {
        assert_eq!(part_colour(GLOW_SHEET, 0.0, 1.0, red(), 0.5), red());
        assert_eq!(part_colour(Vec3::splat(0.7), 0.0, 1.0, red(), 0.5), red());
    }

    /// A pixel with no glow is its sheet colour, its owner's surfaces' share tinted: a bare grey stays as it is, and
    /// an owner's surface lit at half its rendered grey is half its owner's colour.
    #[test]
    fn a_pixel_without_glow_is_only_tinted() {
        let grey = Vec3::splat(0.05);
        assert_eq!(part_colour(grey, 0.0, 0.0, red(), 0.5), grey);
        let lit = part_colour(Vec3::splat(0.25), 1.0, 0.0, red(), 0.5);
        assert!(lit.abs_diff_eq(red() * 0.5, 1e-6), "{lit}");
    }

    /// A pixel half red glow and half dark grey (linear 0.05) holds 0.525 on the sheet: it shows the grey and the red
    /// half and half, (0.327, 0.050, 0.040), a dark red; mixing the red with the sheet's 0.525 would give
    /// (0.564, 0.288, 0.278), a pink.
    #[test]
    fn a_glow_s_edge_mixes_its_owner_s_colour_with_what_lies_beside_it() {
        let edge = part_colour(Vec3::splat(0.525), 0.0, 0.5, red(), 0.5);
        assert!(edge.abs_diff_eq(Vec3::splat(0.025) + red() * 0.5, 1e-6), "{edge}");
        assert!(edge.abs_diff_eq(Vec3::new(0.327, 0.050, 0.040), 1e-3), "{edge}");
    }

    /// A pixel half glow and half owner's surface lit at its rendered grey: the surface's share of what lies beside
    /// the glow is all of it, so the pixel is its owner's colour throughout.
    #[test]
    fn a_glow_s_edge_on_an_owner_s_surface_tints_the_surface_whole() {
        let edge = part_colour(Vec3::splat(0.75), 0.5, 0.5, red(), 0.5);
        assert!(edge.abs_diff_eq(red(), 1e-6), "{edge}");
    }

    /// The render tool's test mound (`tools/render/tests/assets/test_mound`: a plain box standing in a `Terrain`
    /// mound), its sheets as the tool writes them, drawn on maps of one or two tile types as the shader draws it.
    mod terrain {
        use std::path::PathBuf;

        use sc_sim::{CornerPos, Map, SU_PER_GU, Tile, TilePos, TilePresetId};

        use super::super::{NO_TERRAIN, ground_point, part_colour, part_colour_on, tile_colour};
        use super::red;
        use crate::coords::{drawn_at_height, lift, view_to_world};
        use crate::map_render::{ground_tiles, tile_base_color};
        use crate::sprites::{SpriteFile, load_sheet};
        use bevy::prelude::*;

        /// An opaque pixel of the mound's cell: its straight linear colour, its mask's shares, its ground layer's
        /// share and lift (native px), and its centre's offset from the anchor (native px, right and down).
        struct Pixel {
            rgb: Vec3,
            share: f32,
            glow: f32,
            terrain: f32,
            lift: f32,
            offset: Vec2,
        }

        struct Mound {
            file: SpriteFile,
            pixels: Vec<Pixel>,
        }

        /// Where the mound stands on every map: the corner of tiles (3, 3), so that the boundary along the tiles'
        /// row 3 crosses it east to west.
        const AT: Vec2 = Vec2::new(3.0 * SU_PER_GU, 3.0 * SU_PER_GU);

        fn mound() -> Mound {
            let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/terrain/test_mound");
            let text = std::fs::read_to_string(folder.join("sprite.json")).unwrap();
            let file: SpriteFile = serde_json::from_str(&text).unwrap();
            let part = &file.parts[0];
            let size = UVec2::new(part.cell[0] * part.columns, part.cell[1] * part.rows);
            let bytes = |name: &str, srgb: bool| load_sheet(&folder.join(name), srgb, size).unwrap().data.unwrap();
            let sheet = bytes(&part.sheet, true);
            let mask = bytes(&part.mask, false);
            let ground = bytes(part.ground.as_ref().expect("a ground layer"), false);
            let mut pixels = Vec::new();
            for y in 0..part.cell[1] {
                for x in 0..part.cell[0] {
                    let i = 4 * (y * size.x + x) as usize;
                    if sheet[i + 3] < 255 {
                        continue;
                    }
                    let c = Color::srgb_u8(sheet[i], sheet[i + 1], sheet[i + 2]).to_linear();
                    let unit = |b: u8| f32::from(b) / 255.0;
                    pixels.push(Pixel {
                        rgb: Vec3::new(c.red, c.green, c.blue),
                        share: unit(mask[i]),
                        glow: unit(mask[i + 2]),
                        terrain: unit(ground[i]),
                        lift: f32::from(ground[i + 1]),
                        offset: Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
                            - Vec2::new(part.anchor[0] as f32, part.anchor[1] as f32),
                    });
                }
            }
            Mound { file, pixels }
        }

        impl Mound {
            fn su_per_px(&self) -> f32 {
                SU_PER_GU / self.file.px_per_gu as f32
            }

            fn grey(&self) -> f32 {
                self.file.terrain_grey.expect("a terrain grey")
            }

            /// The pixel's colour with the mound standing at `AT` at `height` levels on the map whose tile colours
            /// are `tiles`, its visual drawn lifted by `standing` su: the shader's steps on the CPU.
            fn drawn(&self, p: &Pixel, tiles: &Image, height: f32, standing: f32) -> Vec3 {
                let su = self.su_per_px();
                let centre = view_to_world(drawn_at_height(AT, height)) + Vec2::new(p.offset.x, -p.offset.y) * su;
                let terrain = match p.terrain > 0.0 {
                    true => {
                        (tile_colour(tiles, ground_point(centre, p.lift, su, standing)) / self.grey()).extend(p.terrain)
                    }
                    false => NO_TERRAIN,
                };
                part_colour_on(p.rgb, p.share, p.glow, red(), self.file.team_grey, terrain)
            }

            /// Where the pixel's ground point lies on the map, from the projection alone: its offset from the
            /// anchor plus its lift down the screen, as a ground offset (the ground drawn 1:1).
            fn ground_of(&self, p: &Pixel) -> Vec2 {
                AT + (p.offset + Vec2::new(0.0, p.lift)) * self.su_per_px()
            }

            fn whole_mound(&self) -> impl Iterator<Item = &Pixel> {
                self.pixels.iter().filter(|p| p.terrain == 1.0)
            }
        }

        fn linear(c: Srgba) -> Vec3 {
            let c = c.to_u8_array();
            let l = Color::srgb_u8(c[0], c[1], c[2]).to_linear();
            Vec3::new(l.red, l.green, l.blue)
        }

        /// A 6 × 6 map of Plane, Rugged from tile row `rugged_from` on, its every corner at `height` levels.
        fn map(rugged_from: i32, height: u8) -> Map {
            let mut map = Map::new(6, 6);
            for y in rugged_from.max(0)..6 {
                for x in 0..6 {
                    map.set_tile(TilePos::new(x, y), Tile::new(TilePresetId::RUGGED));
                }
            }
            for y in 0..=6 {
                for x in 0..=6 {
                    map.set_corner(CornerPos::new(x, y), height);
                }
            }
            map
        }

        /// The mound's every whole `Terrain` pixel on `map`, its colour that of the tile under its ground point by
        /// the projection, shaded by its grey: `rgb × tile / terrain_grey`. Returns the tiles they took.
        fn check_mound(m: &Mound, map: &Map, height: f32) -> Vec<TilePos> {
            let tiles = ground_tiles(map);
            let mut took = Vec::new();
            for p in m.whole_mound() {
                let ground = m.ground_of(p);
                let tile = TilePos::containing(ground);
                let expected = p.rgb * linear(tile_base_color(map, tile)) / m.grey();
                let got = m.drawn(p, &tiles, height, lift(height));
                assert!(
                    got.abs_diff_eq(expected, 1e-5),
                    "at {:?}: {got}, not {expected}",
                    p.offset
                );
                took.push(tile);
            }
            assert!(took.len() > 200, "{} whole Terrain pixels", took.len());
            took
        }

        /// (a) On Plane alone, every pixel of the mound is Plane's colour, shaded by its grey.
        #[test]
        fn on_one_tile_type_the_mound_takes_its_colour() {
            let m = mound();
            let map = map(6, 0);
            for tile in check_mound(&m, &map, 0.0) {
                assert_eq!(map.tile(tile).map(|t| t.preset), Some(TilePresetId::PLANE), "{tile:?}");
            }
        }

        /// (b) On Rugged alone, Rugged's.
        #[test]
        fn on_another_tile_type_the_mound_takes_that_one_s() {
            let m = mound();
            let (plane, rugged) = (map(6, 0), map(0, 0));
            check_mound(&m, &rugged, 0.0);
            let (on_plane, on_rugged) = (ground_tiles(&plane), ground_tiles(&rugged));
            let p = m.whole_mound().next().unwrap();
            assert_ne!(m.drawn(p, &on_plane, 0.0, 0.0), m.drawn(p, &on_rugged, 0.0, 0.0));
        }

        /// (c) Across Plane (north) and Rugged (south of the mound's centre), each pixel takes the tile under its
        /// ground point, not under itself: some pixels drawn north of the boundary stand on Rugged.
        #[test]
        fn across_two_tile_types_each_pixel_takes_the_one_under_its_ground_point() {
            let m = mound();
            let map = map(3, 0);
            let took = check_mound(&m, &map, 0.0);
            assert!(
                took.iter().any(|t| t.y < 3) && took.iter().any(|t| t.y >= 3),
                "both types"
            );
            let lifted_across = m
                .whole_mound()
                .filter(|p| p.offset.y < 0.0 && m.ground_of(p).y > AT.y)
                .count();
            assert!(
                lifted_across > 10,
                "{lifted_across} pixels drawn north of the boundary on Rugged"
            );
        }

        /// (d) The box's pixels, and any without a `Terrain` share, are drawn as without the ground on every map.
        #[test]
        fn the_box_is_unchanged_on_every_tile() {
            let m = mound();
            for map in [map(6, 0), map(0, 0), map(3, 0), map(3, 2)] {
                let tiles = ground_tiles(&map);
                let plain: Vec<&Pixel> = m.pixels.iter().filter(|p| p.terrain == 0.0).collect();
                assert!(plain.len() > 100, "{} pixels without Terrain", plain.len());
                for p in plain {
                    let got = m.drawn(p, &tiles, 0.0, 0.0);
                    assert_eq!(got, part_colour(p.rgb, p.share, p.glow, red(), m.file.team_grey));
                    assert_eq!(got, p.rgb.clamp(Vec3::ZERO, Vec3::ONE));
                }
            }
        }

        /// A mound standing on a plateau 2 levels up samples the tiles its footprint covers, as on low ground; with
        /// its visual's height left out, the pixels within that height of the boundary would take the wrong tile.
        #[test]
        fn a_raised_building_samples_the_tiles_it_stands_on() {
            let m = mound();
            let map = map(3, 2);
            check_mound(&m, &map, 2.0);
            let tiles = ground_tiles(&map);
            let wrong = m
                .whole_mound()
                .filter(|p| m.drawn(p, &tiles, 2.0, 0.0) != m.drawn(p, &tiles, 2.0, lift(2.0)))
                .count();
            assert!(wrong > 10, "{wrong} pixels change with the height left out");
        }
    }

    /// A shadow's pipeline, specialized from the 2D pass's transparent set-up, keeps its alpha blend, writes its depth
    /// and draws only strictly in front of it, so that of the shadows all at the shadows' layer's z a pixel takes the
    /// first only; a part's pipeline keeps the 2D pass's set-up.
    #[test]
    fn a_shadow_takes_only_the_pixels_no_shadow_took() {
        let transparent = DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: StencilState::default(),
            bias: DepthBiasState::default(),
        };
        let specialized = |material: &SpriteMaterial| {
            let mut descriptor = RenderPipelineDescriptor {
                depth_stencil: Some(transparent.clone()),
                ..default()
            };
            specialize_depth(&mut descriptor, SpriteKey::from(material));
            let depth = descriptor.depth_stencil.unwrap();
            (depth.depth_write_enabled, depth.depth_compare)
        };
        let (sheet, mask) = (Handle::<Image>::default(), Handle::<Image>::default());
        let shadow = SpriteMaterial::shadow(sheet.clone(), mask.clone(), 0.35);
        assert_eq!(specialized(&shadow), (Some(true), Some(CompareFunction::Greater)));
        assert_eq!(shadow.params.layer_z, DrawLayer::Shadows.base_z());
        assert_eq!(shadow.alpha_mode(), AlphaMode2d::Blend);
        let part = SpriteMaterial::colour(sheet, mask, Color::WHITE, 0.5);
        assert_eq!(specialized(&part), (Some(false), Some(CompareFunction::GreaterEqual)));
    }
}

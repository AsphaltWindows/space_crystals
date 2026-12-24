//! The sprites' 2D material ([`SpriteMaterial`], `sprite.wesl`): a part's cell drawn crisp at any scale, its owner's
//! surfaces tinted, or its ground shadow. The shadows darken the ground once wherever they meet, a unit's parts' and
//! different units' alike (`artifacts/director/art/contract.md > The sprites`): every shadow is drawn at the shadows'
//! layer's one depth, writes it, and refuses a pixel whose depth isn't strictly behind its own ([`specialize_depth`]),
//! so the first shadow to reach a pixel takes it and any other leaves it.

use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin};

use crate::coords::DrawLayer;

/// A sprite part's look: its colour sheet tinted by its owner's colour, or its mask's ground shadow.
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
}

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
            },
            sheet,
            mask,
        }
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
            },
            sheet,
            mask,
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

#[cfg(test)]
mod tests {
    use bevy::render::render_resource::{DepthBiasState, DepthStencilState, StencilState, TextureFormat};

    use super::*;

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

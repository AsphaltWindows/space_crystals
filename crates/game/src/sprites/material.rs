//! The sprites' 2D material ([`SpriteMaterial`], `sprite.wesl`): a part's cell drawn crisp at any scale, its owner's
//! surfaces tinted, or its ground shadow.

use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// A sprite part's look: its colour sheet tinted by its owner's colour, or its mask's ground shadow.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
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
    pub _pad: u32,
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
                _pad: 0,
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
                _pad: 0,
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

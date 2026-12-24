// A sprite part's cell, drawn crisp at any scale, in its owner's colour, or its ground shadow
// (`docs/architecture/art-pipeline.md > In the client`).
import bevy_sprite_render::mesh2d::{vertex_output::VertexOutput, view_bindings::view};

@if(TONEMAP_IN_SHADER)
import bevy_core_pipeline::tonemapping;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;
@if(OKLAB_OUTPUT)
import bevy_render::color_operations::linear_rgb_to_oklab;

struct SpriteParams {
    // The owner's colour, linear.
    team: vec4<f32>,
    // The linear grey the owner's surfaces were rendered in.
    team_grey: f32,
    // The shadow's opacity.
    shadow_alpha: f32,
    // 1 to draw the mask's ground shadow, 0 the colour sheet.
    shadow: u32,
    // A shadow's z, the shadows' layer's: every shadow's depth.
    layer_z: f32,
};

struct FragmentOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: SpriteParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sheet_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var mask: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var mask_sampler: sampler;

// Where to sample so that each native pixel shows whole, its edges antialiased over one screen pixel: the
// texel's centre inside it, and the linear blend of the two texels only within a screen pixel of their edge.
fn crisp_uv(uv: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    let texel = uv * size;
    let edge = floor(texel + 0.5);
    let width = max(fwidth(texel), vec2(1e-5));
    return (edge + clamp((texel - edge) / width, vec2(-0.5), vec2(0.5))) / size;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let uv = crisp_uv(in.uv, vec2<f32>(textureDimensions(sheet)));
    // Transparent texels are black (`crate::sprites`), so a blend at an edge is a premultiplied colour.
    let color = textureSample(sheet, sheet_sampler, uv);
    let marks = textureSample(mask, mask_sampler, uv);
    var out: vec4<f32>;
    var depth = in.position.z;
    if params.shadow != 0u {
        // The layer's one depth, which the first shadow to reach a pixel takes (`material.rs`): only the set texels
        // draw, whole, so that the pixels a shadow takes are as dark as any other's.
        if marks.g < 0.5 {
            discard;
        }
        out = vec4(0.0, 0.0, 0.0, params.shadow_alpha);
        let layer = view.clip_from_world * vec4(in.world_position.xy, params.layer_z, 1.0);
        depth = layer.z / layer.w;
    } else {
        if color.a <= 0.0 {
            discard;
        }
        let rgb = color.rgb / color.a;
        let share = clamp(marks.r / color.a, 0.0, 1.0);
        let tint = mix(vec3(1.0), params.team.rgb / params.team_grey, share);
        // The glow's share: the owner's colour mixed in by it as it is, unshaded, whatever the light.
        let glow = clamp(marks.b / color.a, 0.0, 1.0);
        out = vec4(mix(rgb * tint, params.team.rgb, glow), color.a);
    }
@if(TONEMAP_IN_SHADER)
    out = tonemapping::tone_mapping(out, view.color_grading);
@if(SRGB_OUTPUT)
    out = vec4(linear_to_srgb(out.rgb), out.a);
@if(OKLAB_OUTPUT)
    out = vec4(linear_rgb_to_oklab(out.rgb), out.a);
    return FragmentOutput(out, depth);
}

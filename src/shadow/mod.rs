//! Shared sun-shadow target lifecycle and producer ordering.

use crate::helpers::create_texture;
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use bevy::render::render_resource::{
    AddressMode, CompareFunction, FilterMode, MipmapFilterMode, RenderPassDescriptor, Sampler,
    SamplerDescriptor, Texture, TextureUsages, TextureView,
};
use bevy::render::renderer::{RenderContext, RenderDevice};
use bevy::render::{RenderApp, RenderStartup};
use sns_helper::bevy_gpu::clear_depth;

const SHADOW_MAP_SIZE: u32 = 2048;

/// Uniform contract shared by the lighting shader and shadow producers.
#[derive(ShaderType, Clone, Copy, PartialEq)]
pub struct SunShadowUniform {
    /// Transforms world coordinates into the shadow map's clip space.
    pub clip_from_world: Mat4,
}

/// Shared directional shadow map. The application supplies the world-space
/// light matrix and registers one or more caster producers.
#[derive(Resource)]
pub struct SunShadowMap {
    _texture: Texture,
    /// Depth view written by shadow casters and sampled by lighting.
    pub view: TextureView,
    /// Comparison sampler used when sampling the map.
    pub sampler: Sampler,
    /// Current world-to-shadow clip transform.
    pub clip_from_world: Mat4,
}

/// Ordered stages for the shared directional shadow map.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShadowPassSet {
    /// Clears the sun depth texture before any caster draws.
    Clear,
    /// Application-owned shadow caster producers.
    Casters,
}

/// Installs the shared shadow depth target, clear pass, and caster ordering.
pub struct ShadowPlugin;

impl Plugin for ShadowPlugin {
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init_sun_shadow_map)
            .configure_sets(
                Core3d,
                (ShadowPassSet::Clear, ShadowPassSet::Casters)
                    .chain()
                    .in_set(Core3dSystems::Prepass),
            )
            .add_systems(Core3d, clear_sun_shadow_map.in_set(ShadowPassSet::Clear));
    }
}

fn init_sun_shadow_map(mut commands: Commands, render_device: Res<RenderDevice>) {
    let (texture, view) = create_texture(
        &render_device,
        "sun_shadow_map",
        UVec2::splat(SHADOW_MAP_SIZE),
        bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        1,
    );
    let sampler = render_device.create_sampler(&SamplerDescriptor {
        label: Some("sun_shadow_comparison_sampler"),
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        address_mode_w: AddressMode::ClampToEdge,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: MipmapFilterMode::Nearest,
        compare: Some(CompareFunction::LessEqual),
        ..default()
    });
    commands.insert_resource(SunShadowMap {
        _texture: texture,
        view,
        sampler,
        clip_from_world: Mat4::IDENTITY,
    });
}

fn clear_sun_shadow_map(shadow_map: Option<Res<SunShadowMap>>, mut ctx: RenderContext) {
    let Some(shadow_map) = shadow_map else {
        return;
    };
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("sun_shadow_clear"),
        color_attachments: &[],
        depth_stencil_attachment: Some(clear_depth(&shadow_map.view, 1.0)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_viewport(
        0.0,
        0.0,
        SHADOW_MAP_SIZE as f32,
        SHADOW_MAP_SIZE as f32,
        0.0,
        1.0,
    );
}

use super::environment::EnvironmentLightingData;
use super::light::{FogParams, PointLightData, SunLight};
use crate::RendererShaderSettings;
use crate::shadow::SunShadowUniform;
use bevy::core_pipeline::FullscreenShader;
use bevy::prelude::*;
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendState, CachedRenderPipelineId,
    FragmentState, PipelineCache, RenderPipelineDescriptor, SamplerBindingType, ShaderStages,
    TextureFormat, TextureSampleType,
    binding_types::{
        sampler, storage_buffer_read_only, texture_2d, texture_depth_2d, uniform_buffer,
    },
};
use bevy::render::view::ViewUniform;
use sns_helper::bevy_gpu::color_target;

#[derive(Resource)]
pub(crate) struct FullscreenPipeline {
    pub(crate) fragment_view_layout: BindGroupLayoutDescriptor,
    pub(crate) fragment_layout: BindGroupLayoutDescriptor,
    pub(crate) lighting_layout: BindGroupLayoutDescriptor,
    pub(crate) fragment_pipeline_id: CachedRenderPipelineId,
}

pub(crate) fn init_fullscreen_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
    shader_settings: Res<RendererShaderSettings>,
) {
    let fragment_view_layout = BindGroupLayoutDescriptor::new(
        "fullscreen_fragment_view_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (uniform_buffer::<ViewUniform>(true),),
        ),
    );
    let fragment_layout = BindGroupLayoutDescriptor::new(
        "fullscreen_gbuffer_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
            ),
        ),
    );
    let lighting_layout = BindGroupLayoutDescriptor::new(
        "fullscreen_lighting_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                uniform_buffer::<SunLight>(false),
                texture_depth_2d(),
                sampler(SamplerBindingType::Comparison),
                uniform_buffer::<SunShadowUniform>(false),
                storage_buffer_read_only::<Vec<PointLightData>>(false),
                uniform_buffer::<FogParams>(false),
                uniform_buffer::<EnvironmentLightingData>(false),
            ),
        ),
    );
    let shader = asset_server.load::<Shader>(shader_settings.fullscreen_shader_path().to_owned());

    let fragment_pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("fullscreen_deferred_lighting_pipeline".into()),
        layout: vec![
            fragment_view_layout.clone(),
            fragment_layout.clone(),
            lighting_layout.clone(),
        ],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            entry_point: Some("fragment".into()),
            targets: vec![Some(color_target(
                TextureFormat::Rgba8UnormSrgb,
                Some(BlendState::ALPHA_BLENDING),
            ))],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(FullscreenPipeline {
        fragment_view_layout,
        fragment_layout,
        lighting_layout,
        fragment_pipeline_id,
    });
}

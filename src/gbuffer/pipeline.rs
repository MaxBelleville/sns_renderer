use super::material::DeferredObject;
use crate::RendererShaderSettings;
use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::prelude::*;
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, BlendState, CachedRenderPipelineId, ColorTargetState,
    CompareFunction, FragmentState, MultisampleState, PipelineCache, RenderPipelineDescriptor,
    ShaderStages, TextureFormat, VertexState, binding_types::uniform_buffer,
};
use bevy::render::view::ViewUniform;
use sns_helper::bevy_gpu::{color_target, depth_stencil, triangles};

#[derive(Resource)]
pub(crate) struct GbufferPipeline {
    pub(crate) view_layout: BindGroupLayoutDescriptor,
    pub(crate) empty_layout: BindGroupLayoutDescriptor,
    pub(crate) object_layout: BindGroupLayoutDescriptor,
    pub(crate) object_pipeline: CachedRenderPipelineId,
}

pub(crate) fn init_gbuffer_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
    shader_settings: Res<RendererShaderSettings>,
) {
    let view_layout = BindGroupLayoutDescriptor::new(
        "deferred_view_bind_group_layout",
        &[uniform_buffer::<ViewUniform>(true)
            .build(0, ShaderStages::VERTEX | ShaderStages::FRAGMENT)],
    );
    let empty_layout = BindGroupLayoutDescriptor::new("deferred_empty_bind_group_layout", &[]);
    let object_layout = BindGroupLayoutDescriptor::new(
        "deferred_object_bind_group_layout",
        &[uniform_buffer::<DeferredObject>(false)
            .build(1, ShaderStages::VERTEX | ShaderStages::FRAGMENT)],
    );
    let shader =
        asset_server.load::<Shader>(shader_settings.deferred_mesh_shader_path().to_owned());
    let object_pipeline = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("deferred_mesh_gbuffer_pipeline".into()),
        layout: group_layouts(
            &empty_layout,
            &[(0, view_layout.clone()), (3, object_layout.clone())],
        ),
        vertex: VertexState {
            shader: shader.clone(),
            entry_point: Some("object_vertex".into()),
            constants: vec![],
            shader_defs: vec![],
            buffers: vec![position_normal_layout()],
        },
        fragment: Some(FragmentState {
            shader,
            entry_point: Some("object_fragment".into()),
            targets: gbuffer_targets(),
            ..default()
        }),
        primitive: triangles(false),
        depth_stencil: Some(depth_stencil(
            CORE_3D_DEPTH_FORMAT,
            CompareFunction::GreaterEqual,
        )),
        multisample: MultisampleState {
            count: crate::helpers::gbuffer_samples(),
            ..default()
        },
        ..default()
    });

    commands.insert_resource(GbufferPipeline {
        view_layout,
        empty_layout,
        object_layout,
        object_pipeline,
    });
}

fn group_layouts(
    empty: &BindGroupLayoutDescriptor,
    groups: &[(usize, BindGroupLayoutDescriptor)],
) -> Vec<BindGroupLayoutDescriptor> {
    let count = groups
        .iter()
        .map(|(index, _)| *index + 1)
        .max()
        .unwrap_or(0);
    let mut layouts = vec![empty.clone(); count];
    for (index, layout) in groups {
        layouts[*index] = layout.clone();
    }
    layouts
}

fn position_normal_layout() -> bevy::mesh::VertexBufferLayout {
    use bevy::render::render_resource::{VertexAttribute, VertexFormat, VertexStepMode};
    bevy::mesh::VertexBufferLayout {
        array_stride: 24,
        step_mode: VertexStepMode::Vertex,
        attributes: vec![
            VertexAttribute {
                format: VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            VertexAttribute {
                format: VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
        ],
    }
}

fn gbuffer_targets() -> Vec<Option<ColorTargetState>> {
    [
        TextureFormat::Rgba16Float,
        TextureFormat::Rgba16Float,
        TextureFormat::Rgba16Float,
        TextureFormat::R32Float,
    ]
    .into_iter()
    .map(|format| Some(color_target(format, Some(BlendState::REPLACE))))
    .collect()
}

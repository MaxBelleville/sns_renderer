use super::material::{DeferredObject, ExtractedDeferredMeshes};
use super::pipeline::GbufferPipeline;
use crate::FirstFrameTiming;
use crate::helpers::GBufferTargets;
use bevy::color::LinearRgba;
use bevy::prelude::*;
use bevy::render::mesh::allocator::MeshAllocator;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntry, BufferId, IndexFormat, PipelineCache, RenderPassDescriptor,
    UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ViewTarget, ViewUniformOffset, ViewUniforms};
use sns_helper::bevy_gpu::{clear_color, clear_depth, load_color, load_depth};
use std::time::Instant;

#[derive(Resource, Default)]
pub(crate) struct CachedGbufferBindGroups {
    view: Option<(BufferId, BindGroup)>,
    empty: Option<BindGroup>,
    objects: Vec<(DeferredObject, UniformBuffer<DeferredObject>, BindGroup)>,
}

pub(crate) fn clear_gbuffer(
    view: ViewQuery<&ViewTarget>,
    render_device: Res<RenderDevice>,
    mut targets: ResMut<GBufferTargets>,
    mut timing: ResMut<FirstFrameTiming>,
    mut ctx: RenderContext,
) {
    let view_target = view.into_inner();
    let size = UVec2::new(
        view_target.main_texture().width(),
        view_target.main_texture().height(),
    );
    targets.ensure(&render_device, size);
    let Some(views) = targets.views() else {
        return;
    };
    timing.gbuffer_started_at.get_or_insert_with(Instant::now);

    let clear = LinearRgba::NONE;
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("deferred_gbuffer_clear"),
        color_attachments: &[
            Some(clear_color(
                views.albedo.view,
                views.albedo.resolve_target,
                clear,
            )),
            Some(clear_color(
                views.normal.view,
                views.normal.resolve_target,
                clear,
            )),
            Some(clear_color(
                views.material.view,
                views.material.resolve_target,
                clear,
            )),
            Some(clear_color(
                views.linear_depth.view,
                views.linear_depth.resolve_target,
                clear,
            )),
        ],
        depth_stencil_attachment: Some(clear_depth(views.depth_attachment, 0.0)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_viewport(0.0, 0.0, size.x as f32, size.y as f32, 0.0, 1.0);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_deferred_meshes(
    view: ViewQuery<(&ViewTarget, &ViewUniformOffset)>,
    pipeline: Option<Res<GbufferPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    view_uniforms: Res<ViewUniforms>,
    targets: Res<GBufferTargets>,
    extracted: Res<ExtractedDeferredMeshes>,
    mesh_allocator: Res<MeshAllocator>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut cached: ResMut<CachedGbufferBindGroups>,
    mut ctx: RenderContext,
) {
    if extracted.0.is_empty() || targets.views().is_none() {
        return;
    }
    let Some(pipeline) = pipeline else {
        return;
    };
    let Some(render_pipeline) = pipeline_cache.get_render_pipeline(pipeline.object_pipeline) else {
        return;
    };
    let (_view_target, view_uniform_offset) = view.into_inner();
    let Some(view_binding) = view_uniforms.uniforms.binding() else {
        return;
    };
    let Some(view_buffer) = view_uniforms.uniforms.buffer() else {
        return;
    };

    if cached.view.as_ref().map(|(id, _)| *id) != Some(view_buffer.id()) {
        let bind_group = render_device.create_bind_group(
            "deferred_view_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipeline.view_layout),
            &[BindGroupEntry {
                binding: 0,
                resource: view_binding,
            }],
        );
        cached.view = Some((view_buffer.id(), bind_group));
    }
    if cached.empty.is_none() {
        cached.empty = Some(render_device.create_bind_group(
            "deferred_empty_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipeline.empty_layout),
            &[],
        ));
    }

    let object_uniforms = extracted
        .0
        .iter()
        .map(|entity| DeferredObject {
            model: entity.model,
            base_color: entity.material.base_color.to_linear().to_vec4(),
            params: Vec4::new(
                entity.material.roughness,
                entity.material.metallic,
                f32::from(entity.material.receive_shadow),
                3.0,
            ),
        })
        .collect::<Vec<_>>();
    for uniform in &object_uniforms {
        if cached.objects.iter().any(|(key, _, _)| key == uniform) {
            continue;
        }
        let mut uniform_buffer = UniformBuffer::from(*uniform);
        uniform_buffer.write_buffer(&render_device, &render_queue);
        let bind_group = render_device.create_bind_group(
            "deferred_object_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipeline.object_layout),
            &[BindGroupEntry {
                binding: 1,
                resource: uniform_buffer.binding().expect("uniform buffer written"),
            }],
        );
        cached.objects.push((*uniform, uniform_buffer, bind_group));
    }

    let Some(views) = targets.views() else {
        return;
    };
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("deferred_mesh_gbuffer_pass"),
        color_attachments: &[
            Some(load_color(views.albedo.view, views.albedo.resolve_target)),
            Some(load_color(views.normal.view, views.normal.resolve_target)),
            Some(load_color(
                views.material.view,
                views.material.resolve_target,
            )),
            Some(load_color(
                views.linear_depth.view,
                views.linear_depth.resolve_target,
            )),
        ],
        depth_stencil_attachment: Some(load_depth(views.depth_attachment)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(render_pipeline);
    let empty = cached.empty.as_ref().expect("empty group was initialized");
    let view_group = cached.view.as_ref().expect("view group was initialized");
    pass.set_bind_group(0, &view_group.1, &[view_uniform_offset.offset]);
    pass.set_bind_group(1, empty, &[]);
    pass.set_bind_group(2, empty, &[]);

    for (entity, uniform) in extracted.0.iter().zip(&object_uniforms) {
        let (Some(vertex_slice), Some(index_slice)) = (
            mesh_allocator.mesh_vertex_slice(&entity.mesh.id()),
            mesh_allocator.mesh_index_slice(&entity.mesh.id()),
        ) else {
            continue;
        };
        let Some((_, _, object_group)) = cached.objects.iter().find(|(key, _, _)| key == uniform)
        else {
            continue;
        };
        pass.set_bind_group(3, object_group, &[]);
        pass.set_vertex_buffer(0, vertex_slice.buffer.slice(..));
        pass.set_index_buffer(index_slice.buffer.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(
            index_slice.range.start..index_slice.range.end,
            vertex_slice.range.start as i32,
            0..1,
        );
    }
}

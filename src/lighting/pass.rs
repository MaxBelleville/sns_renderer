use super::at::FullscreenPipeline;
use super::environment::EnvironmentLightingData;
use super::light::{FogParams, PointLightData, PointLightsData, SunLight, SunLightData};
use crate::FirstFrameTiming;
use crate::helpers::GBufferTargets;
use crate::shadow::{SunShadowMap, SunShadowUniform};
use bevy::color::LinearRgba;
use bevy::log::info;
use bevy::prelude::*;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupEntry, BufferId, PipelineCache, RenderPassDescriptor,
    StorageBuffer, UniformBuffer,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ViewTarget, ViewUniformOffset, ViewUniforms};
use sns_helper::bevy_gpu::clear_color;

struct CachedFullscreenLighting {
    sun: SunLight,
    point_lights: Vec<PointLightData>,
    shadow: SunShadowUniform,
    fog: FogParams,
    environment: EnvironmentLightingData,
    sun_uniform: UniformBuffer<SunLight>,
    point_lights_storage: StorageBuffer<Vec<PointLightData>>,
    shadow_uniform: UniformBuffer<SunShadowUniform>,
    fog_uniform: UniformBuffer<FogParams>,
    environment_uniform: UniformBuffer<EnvironmentLightingData>,
    bind_group: Option<BindGroup>,
}

#[derive(Resource, Default)]
pub(crate) struct CachedFullscreenBindGroups {
    gbuffer_bind_group: Option<(u64, BindGroup)>,
    view_bind_group: Option<(BufferId, BindGroup)>,
    lighting: Option<CachedFullscreenLighting>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn fullscreen_pass(
    view: ViewQuery<(&ViewTarget, &ViewUniformOffset)>,
    pipeline: Option<Res<FullscreenPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    view_uniforms: Res<ViewUniforms>,
    targets: Res<GBufferTargets>,
    mut cached: ResMut<CachedFullscreenBindGroups>,
    timing_state: Res<FogParams>,
    environment_data: Res<EnvironmentLightingData>,
    mut first_frame_timing: ResMut<FirstFrameTiming>,
    sun_data: Res<SunLightData>,
    point_lights_data: Res<PointLightsData>,
    shadow_map: Res<SunShadowMap>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    mut ctx: RenderContext,
) {
    let Some(pipeline) = pipeline else {
        return;
    };
    let Some(render_pipeline) = pipeline_cache.get_render_pipeline(pipeline.fragment_pipeline_id)
    else {
        return;
    };
    let (view_target, view_uniform_offset) = view.into_inner();
    let Some(view_binding) = view_uniforms.uniforms.binding() else {
        return;
    };
    let Some(view_buffer) = view_uniforms.uniforms.buffer() else {
        return;
    };
    let Some(views) = targets.views() else {
        return;
    };
    let Some(target_id) = targets.id() else {
        return;
    };

    let sun = SunLight {
        direction: sun_data.direction,
        color: sun_data.color,
    };
    let shadow = SunShadowUniform {
        clip_from_world: shadow_map.clip_from_world,
    };

    let mut lighting = cached
        .lighting
        .take()
        .unwrap_or_else(|| CachedFullscreenLighting {
            sun,
            point_lights: point_lights_data.lights.clone(),
            shadow,
            fog: *timing_state,
            environment: *environment_data,
            sun_uniform: UniformBuffer::from(sun),
            point_lights_storage: StorageBuffer::from(point_lights_data.lights.clone()),
            shadow_uniform: UniformBuffer::from(shadow),
            fog_uniform: UniformBuffer::from(*timing_state),
            environment_uniform: UniformBuffer::from(*environment_data),
            bind_group: None,
        });
    let point_count_changed = lighting.point_lights.len() != point_lights_data.lights.len();
    let lighting_changed = lighting.bind_group.is_none()
        || lighting.sun != sun
        || lighting.point_lights != point_lights_data.lights
        || lighting.shadow != shadow
        || lighting.fog != *timing_state
        || lighting.environment != *environment_data;
    if lighting_changed {
        lighting.sun = sun;
        lighting.point_lights.clone_from(&point_lights_data.lights);
        lighting.shadow = shadow;
        lighting.fog = *timing_state;
        lighting.environment = *environment_data;
        lighting.sun_uniform.set(sun);
        if point_count_changed {
            lighting.point_lights_storage = StorageBuffer::from(point_lights_data.lights.clone());
        } else {
            lighting
                .point_lights_storage
                .set(point_lights_data.lights.clone());
        }
        lighting.shadow_uniform.set(shadow);
        lighting.fog_uniform.set(*timing_state);
        lighting.environment_uniform.set(*environment_data);
        lighting
            .sun_uniform
            .write_buffer(&render_device, &render_queue);
        lighting
            .point_lights_storage
            .write_buffer(&render_device, &render_queue);
        lighting
            .shadow_uniform
            .write_buffer(&render_device, &render_queue);
        lighting
            .fog_uniform
            .write_buffer(&render_device, &render_queue);
        lighting
            .environment_uniform
            .write_buffer(&render_device, &render_queue);
        lighting.bind_group = Some(
            render_device.create_bind_group(
                "fullscreen_lighting_bind_group",
                &pipeline_cache.get_bind_group_layout(&pipeline.lighting_layout),
                &BindGroupEntries::sequential((
                    lighting.sun_uniform.binding().expect("sun uniform written"),
                    &shadow_map.view,
                    &shadow_map.sampler,
                    lighting
                        .shadow_uniform
                        .binding()
                        .expect("shadow uniform written"),
                    lighting
                        .point_lights_storage
                        .binding()
                        .expect("point lights buffer written"),
                    lighting.fog_uniform.binding().expect("fog uniform written"),
                    lighting
                        .environment_uniform
                        .binding()
                        .expect("environment uniform written"),
                )),
            ),
        );
    }
    cached.lighting = Some(lighting);

    if cached.gbuffer_bind_group.as_ref().map(|(id, _)| *id) != Some(target_id) {
        let bind_group = render_device.create_bind_group(
            "fullscreen_gbuffer_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipeline.fragment_layout),
            &BindGroupEntries::sequential((
                views.albedo.resolved,
                views.normal.resolved,
                views.material.resolved,
                views.linear_depth.resolved,
            )),
        );
        cached.gbuffer_bind_group = Some((target_id, bind_group));
    }
    if cached.view_bind_group.as_ref().map(|(id, _)| *id) != Some(view_buffer.id()) {
        let bind_group = render_device.create_bind_group(
            "fullscreen_view_bind_group",
            &pipeline_cache.get_bind_group_layout(&pipeline.fragment_view_layout),
            &[BindGroupEntry {
                binding: 0,
                resource: view_binding,
            }],
        );
        cached.view_bind_group = Some((view_buffer.id(), bind_group));
    }

    let gbuffer_group = &cached.gbuffer_bind_group.as_ref().unwrap().1;
    let view_group = &cached.view_bind_group.as_ref().unwrap().1;
    let lighting_group = cached
        .lighting
        .as_ref()
        .and_then(|lighting| lighting.bind_group.as_ref())
        .expect("lighting bind group was created");

    let post_process = view_target.post_process_write();
    let mut pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("fullscreen_deferred_lighting"),
            color_attachments: &[Some(clear_color(
                post_process.destination,
                None,
                LinearRgba::NONE,
            ))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    pass.set_pipeline(render_pipeline);
    pass.set_bind_group(0, view_group, &[view_uniform_offset.offset]);
    pass.set_bind_group(1, gbuffer_group, &[]);
    pass.set_bind_group(2, lighting_group, &[]);
    pass.draw(0..3, 0..1);
    drop(pass);

    if !first_frame_timing.logged {
        if let Some(gbuffer_started_at) = first_frame_timing.gbuffer_started_at.take() {
            let ms_since_renderer_start = first_frame_timing
                .renderer_started_at
                .map_or(0.0, |started| started.elapsed().as_secs_f64() * 1000.0);
            info!(
                first_frame_recording_ms = gbuffer_started_at.elapsed().as_secs_f64() * 1000.0,
                ms_since_renderer_start,
                "First G-buffer image encoded; timing excludes GPU execution and presentation"
            );
            first_frame_timing.logged = true;
        }
    }
}

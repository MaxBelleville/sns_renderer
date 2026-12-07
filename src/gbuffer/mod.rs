//! Shared G-buffer contract and generic Bevy mesh producer.

mod material;
mod pass;
mod pipeline;

pub use crate::helpers::{GBufferColorTarget, GBufferTargets, GBufferViews};
pub use material::DeferredMaterial;

use crate::FirstFrameTiming;
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::{ExtractSchedule, RenderApp, RenderStartup};

/// Ordered stages for all producers of the shared G-buffer.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GBufferPassSet {
    /// Clears all G-buffer targets and the shared reverse-Z depth buffer.
    Clear,
    /// Application-owned geometry producers, including BrickHub geometry.
    Producers,
    /// Generic Bevy meshes using [`DeferredMaterial`].
    DeferredMeshes,
}

/// Installs the shared targets, clear pass, and generic Bevy-mesh producer.
pub struct GBufferPlugin;

impl Plugin for GBufferPlugin {
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<GBufferTargets>()
            .init_resource::<FirstFrameTiming>()
            .init_resource::<pass::CachedGbufferBindGroups>()
            .init_resource::<material::ExtractedDeferredMeshes>()
            .add_systems(ExtractSchedule, material::extract_deferred_meshes)
            .add_systems(RenderStartup, pipeline::init_gbuffer_pipeline)
            .configure_sets(
                Core3d,
                (
                    GBufferPassSet::Clear,
                    GBufferPassSet::Producers,
                    GBufferPassSet::DeferredMeshes,
                )
                    .chain()
                    .in_set(Core3dSystems::MainPass),
            )
            .add_systems(Core3d, pass::clear_gbuffer.in_set(GBufferPassSet::Clear))
            .add_systems(
                Core3d,
                pass::draw_deferred_meshes.in_set(GBufferPassSet::DeferredMeshes),
            );
    }
}

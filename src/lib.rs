//! Reusable opaque deferred-rendering core for Bevy applications.
//!
//! Add [`RendererPlugins`] after Bevy's `DefaultPlugins`. Applications can
//! contribute geometry through [`GBufferPassSet::Producers`] and shadow depth
//! through [`ShadowPassSet::Casters`].
#![deny(missing_docs)]

mod assets;
mod helpers;
mod settings;

pub mod gbuffer;
pub mod lighting;
pub mod shadow;

pub use gbuffer::{DeferredMaterial, GBufferPassSet, GBufferTargets, GBufferViews};
pub use lighting::{
    EnvironmentLightingData, FogParams, PointLightData, PointLightsData,
    RendererEnvironmentProfile, SunLightData,
};
pub use settings::RendererShaderSettings;
pub use shadow::{ShadowPassSet, SunShadowMap, SunShadowUniform};

/// MSAA sample count used by all producers of the shared G-buffer.
pub fn gbuffer_sample_count() -> u32 {
    helpers::gbuffer_samples()
}

use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use bevy::render::RenderApp;
use std::time::Instant;

/// All plugins that make up the deferred renderer. Add after `DefaultPlugins`.
pub struct RendererPlugins;

impl PluginGroup for RendererPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(assets::RendererAssetsPlugin)
            .add(gbuffer::GBufferPlugin)
            .add(shadow::ShadowPlugin)
            .add(lighting::LightingPlugin)
            .add(RendererPlugin)
    }
}

/// Initializes renderer-wide render-world state.
pub struct RendererPlugin;

impl Plugin for RendererPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FogParams>()
            .init_resource::<SunLightData>()
            .init_resource::<PointLightsData>()
            .init_resource::<EnvironmentLightingData>();
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<GBufferTargets>()
            .insert_resource(FirstFrameTiming {
                renderer_started_at: Some(Instant::now()),
                ..default()
            });
    }
}

#[derive(Resource, Default)]
pub(crate) struct FirstFrameTiming {
    pub(crate) renderer_started_at: Option<Instant>,
    pub(crate) gbuffer_started_at: Option<Instant>,
    pub(crate) logged: bool,
}

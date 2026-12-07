//! Fullscreen deferred lighting and public scene-light inputs.

mod at;
#[expect(
    missing_docs,
    reason = "MakeAsset generates public loader and getter methods without documentation"
)]
mod environment;
mod light;
mod pass;

pub use environment::{EnvironmentLightingData, RendererEnvironmentProfile};
pub use light::{FogParams, PointLightData, PointLightsData, SunLightData};

use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::extract_resource::ExtractResourcePlugin;
use bevy::render::{RenderApp, RenderStartup};

/// Installs the fullscreen composite and extracts explicit lighting inputs.
pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractResourcePlugin::<SunLightData>::default(),
            ExtractResourcePlugin::<PointLightsData>::default(),
            ExtractResourcePlugin::<FogParams>::default(),
            ExtractResourcePlugin::<EnvironmentLightingData>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<pass::CachedFullscreenBindGroups>()
            .add_systems(RenderStartup, at::init_fullscreen_pipeline)
            .add_systems(
                Core3d,
                pass::fullscreen_pass.in_set(Core3dSystems::PostProcess),
            );
    }
}

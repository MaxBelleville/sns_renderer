//! Renderer inputs extracted from the application's scene.

use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_resource::ExtractResource;
use bevy::render::render_resource::ShaderType;

/// Directional light data provided to the deferred lighting pass.
#[derive(Resource, Clone, Copy, Default, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
pub struct SunLightData {
    /// Direction toward the sun in world space.
    pub direction: Vec3,
    /// Linear RGB sun intensity.
    pub color: Vec3,
}

/// One point-light input for the deferred lighting pass.
#[derive(Clone, Copy, Default, PartialEq, ShaderType)]
pub struct PointLightData {
    /// World-space position.
    pub position: Vec3,
    /// Maximum influence distance in world units.
    pub range: f32,
    /// Linear RGB intensity.
    pub color: Vec3,
    /// Explicit padding for shader storage alignment.
    pub _pad: f32,
}

/// Point-light collection supplied by the application.
#[derive(Resource, Default, Clone, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
pub struct PointLightsData {
    /// Active point lights.
    pub lights: Vec<PointLightData>,
}

/// Linear camera-distance fog range, expressed in world units.
#[derive(Resource, ShaderType, Clone, Copy, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
pub struct FogParams {
    /// Distance at which fog starts blending in.
    pub start: f32,
    /// Distance at which fog reaches its target color.
    pub end: f32,
    _pad: Vec2,
}

impl FogParams {
    /// Sets the start and end distances for linear-distance fog.
    pub fn new(start: f32, end: f32) -> Self {
        Self {
            start,
            end,
            _pad: Vec2::ZERO,
        }
    }
}

impl Default for FogParams {
    fn default() -> Self {
        Self::new(400.0, 760.0)
    }
}

#[derive(ShaderType, Clone, Copy, PartialEq)]
pub(crate) struct SunLight {
    pub(crate) direction: Vec3,
    pub(crate) color: Vec3,
}

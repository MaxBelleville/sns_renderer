use super::light::{FogParams, SunLightData};
use bevy::prelude::{App, Resource, Vec3};
use bevy::render::extract_resource::ExtractResource;
use bevy::render::render_resource::ShaderType;
use sns_asset_manager::prelude::MakeAsset;

/// Static appearance settings for the renderer's sky, fog, reflections, sun,
/// and ambient lighting.
///
/// Load this as a static `sns_asset_manager` asset. Call [`Self::initialize`]
/// with the selected profile before adding [`crate::RendererPlugins`]. The
/// resulting sun and fog resources remain the existing dynamic renderer
/// inputs and can still be changed by the application at runtime.
#[derive(Debug, Clone, MakeAsset)]
#[exclude_from_rhai]
pub struct RendererEnvironmentProfile {
    fog_start: f32,
    fog_end: f32,
    fog_lower: [f32; 3],
    fog_upper: [f32; 3],
    sky_lower: [f32; 3],
    sky_upper: [f32; 3],
    reflection_lower: [f32; 3],
    reflection_upper: [f32; 3],
    sun_direction: [f32; 3],
    sun_color: [f32; 3],
    ambient_diffuse: [f32; 3],
    ambient_metallic: [f32; 3],
}

impl RendererEnvironmentProfile {
    /// Validates and seeds the renderer's runtime environment resources.
    ///
    /// Call before adding [`crate::RendererPlugins`]. Later application
    /// updates to [`SunLightData`] and [`FogParams`] remain supported.
    pub fn initialize(&self, app: &mut App) -> Result<(), String> {
        self.validate()?;

        app.insert_resource(EnvironmentLightingData {
            sky_lower: vec3(self.sky_lower),
            sky_upper: vec3(self.sky_upper),
            fog_lower: vec3(self.fog_lower),
            fog_upper: vec3(self.fog_upper),
            reflection_lower: vec3(self.reflection_lower),
            reflection_upper: vec3(self.reflection_upper),
            ambient_diffuse: vec3(self.ambient_diffuse),
            ambient_metallic: vec3(self.ambient_metallic),
        })
        .insert_resource(SunLightData {
            direction: vec3(self.sun_direction).normalize(),
            color: vec3(self.sun_color),
        })
        .insert_resource(FogParams::new(self.fog_start, self.fog_end));

        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if !self.fog_start.is_finite()
            || !self.fog_end.is_finite()
            || self.fog_start < 0.0
            || self.fog_end <= self.fog_start
        {
            return Err(
                "environment fog distances must be finite, nonnegative, and increasing".to_owned(),
            );
        }

        validate_color("fog_lower", self.fog_lower)?;
        validate_color("fog_upper", self.fog_upper)?;
        validate_color("sky_lower", self.sky_lower)?;
        validate_color("sky_upper", self.sky_upper)?;
        validate_color("reflection_lower", self.reflection_lower)?;
        validate_color("reflection_upper", self.reflection_upper)?;
        validate_color("sun_color", self.sun_color)?;
        validate_color("ambient_diffuse", self.ambient_diffuse)?;
        validate_color("ambient_metallic", self.ambient_metallic)?;

        let direction = vec3(self.sun_direction);
        if !direction.is_finite() || direction.length_squared() <= f32::EPSILON {
            return Err("environment sun_direction must be finite and nonzero".to_owned());
        }

        Ok(())
    }
}

impl Default for RendererEnvironmentProfile {
    fn default() -> Self {
        Self {
            fog_start: 400.0,
            fog_end: 760.0,
            fog_lower: [0.02, 0.03, 0.06],
            fog_upper: [0.10, 0.14, 0.23],
            sky_lower: [1.0, 1.0, 1.0],
            sky_upper: [1.0, 1.0, 1.0],
            reflection_lower: [0.05, 0.07, 0.12],
            reflection_upper: [0.30, 0.36, 0.48],
            sun_direction: [0.5, 1.0, 0.5],
            sun_color: [1.0, 1.0, 1.0],
            ambient_diffuse: [0.12, 0.12, 0.12],
            ambient_metallic: [0.10, 0.10, 0.10],
        }
    }
}

/// Runtime shader inputs for the renderer's sky, fog, reflections, and ambient
/// lighting. Applications may replace this resource to change those values.
#[derive(Resource, Clone, Copy, Debug, PartialEq, ShaderType, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct EnvironmentLightingData {
    /// Sky gradient color at the lower end of the view direction.
    pub sky_lower: Vec3,
    /// Sky gradient color at the upper end of the view direction.
    pub sky_upper: Vec3,
    /// Fog gradient color at the lower end of the view direction.
    pub fog_lower: Vec3,
    /// Fog gradient color at the upper end of the view direction.
    pub fog_upper: Vec3,
    /// Reflection gradient color at the lower end of the view direction.
    pub reflection_lower: Vec3,
    /// Reflection gradient color at the upper end of the view direction.
    pub reflection_upper: Vec3,
    /// Ambient term used for diffuse surfaces.
    pub ambient_diffuse: Vec3,
    /// Ambient term used for metallic surfaces.
    pub ambient_metallic: Vec3,
}

impl Default for EnvironmentLightingData {
    fn default() -> Self {
        Self::from(&RendererEnvironmentProfile::default())
    }
}

impl From<&RendererEnvironmentProfile> for EnvironmentLightingData {
    fn from(profile: &RendererEnvironmentProfile) -> Self {
        Self {
            sky_lower: vec3(profile.sky_lower),
            sky_upper: vec3(profile.sky_upper),
            fog_lower: vec3(profile.fog_lower),
            fog_upper: vec3(profile.fog_upper),
            reflection_lower: vec3(profile.reflection_lower),
            reflection_upper: vec3(profile.reflection_upper),
            ambient_diffuse: vec3(profile.ambient_diffuse),
            ambient_metallic: vec3(profile.ambient_metallic),
        }
    }
}

fn validate_color(name: &str, color: [f32; 3]) -> Result<(), String> {
    if color
        .iter()
        .any(|channel| !channel.is_finite() || *channel < 0.0)
    {
        return Err(format!(
            "environment {name} channels must be finite and nonnegative"
        ));
    }
    Ok(())
}

fn vec3(value: [f32; 3]) -> Vec3 {
    Vec3::new(value[0], value[1], value[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_seeds_the_previous_renderer_environment_values() {
        let mut app = App::new();
        let profile = RendererEnvironmentProfile::default();
        profile.initialize(&mut app).unwrap();

        assert!(
            *app.world().resource::<SunLightData>()
                == SunLightData {
                    direction: vec3([0.5, 1.0, 0.5]).normalize(),
                    color: Vec3::ONE,
                }
        );
        assert!(*app.world().resource::<FogParams>() == FogParams::new(400.0, 760.0));
        let environment = *app.world().resource::<EnvironmentLightingData>();
        assert_eq!(environment, EnvironmentLightingData::from(&profile));
        assert_eq!(environment.sky_lower, Vec3::ONE);
        assert_eq!(environment.sky_upper, Vec3::ONE);
        assert_eq!(environment.fog_lower, vec3([0.02, 0.03, 0.06]));
        assert_eq!(environment.reflection_upper, vec3([0.30, 0.36, 0.48]));
        assert_eq!(environment.ambient_diffuse, vec3([0.12, 0.12, 0.12]));
        assert_eq!(environment.ambient_metallic, vec3([0.10, 0.10, 0.10]));
    }

    #[test]
    fn profile_initialization_rejects_invalid_fog_range() {
        let profile = RendererEnvironmentProfile {
            fog_start: 760.0,
            ..RendererEnvironmentProfile::default()
        };

        assert!(
            profile
                .initialize(&mut App::new())
                .unwrap_err()
                .contains("fog distances")
        );
    }

    #[test]
    fn profile_initialization_rejects_zero_sun_direction() {
        let profile = RendererEnvironmentProfile {
            sun_direction: [0.0, 0.0, 0.0],
            ..RendererEnvironmentProfile::default()
        };

        assert!(
            profile
                .initialize(&mut App::new())
                .unwrap_err()
                .contains("sun_direction")
        );
    }

    #[test]
    fn asset_registry_loads_a_typed_environment_profile() {
        use sns_asset_manager::prelude::RegistryResource;
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "sns_renderer_environment_profile_{}_{}",
            std::process::id(),
            unique
        ));
        fs::create_dir(&directory).unwrap();
        fs::write(
            directory.join("profile.bundle.ron"),
            "(namespace: \"test\", version: \"0.1.0\")",
        )
        .unwrap();
        fs::write(
            directory.join("profile.ron"),
            r#"(
                asset_name: "default",
                asset_type: Static,
                struct_name: "RendererEnvironmentProfile",
                data: (
                    fog_start: 400.0,
                    fog_end: 760.0,
                    fog_lower: [0.02, 0.03, 0.06],
                    fog_upper: [0.10, 0.14, 0.23],
                    sky_lower: [1.0, 1.0, 1.0],
                    sky_upper: [1.0, 1.0, 1.0],
                    reflection_lower: [0.05, 0.07, 0.12],
                    reflection_upper: [0.30, 0.36, 0.48],
                    sun_direction: [0.5, 0.8, 0.4],
                    sun_color: [1.0, 1.0, 1.0],
                    ambient_diffuse: [0.12, 0.12, 0.12],
                    ambient_metallic: [0.10, 0.10, 0.10],
                ),
            )"#,
        )
        .unwrap();

        let result = (|| {
            let mut registry = RegistryResource::default();
            registry
                .process_assets(vec![directory.to_string_lossy().into_owned()], false)
                .map_err(|error| error.to_string())?;
            let profiles = registry.get_all::<RendererEnvironmentProfile>();
            if profiles.len() != 1 {
                return Err(format!(
                    "expected one loaded profile, got {}",
                    profiles.len()
                ));
            }

            let mut app = App::new();
            profiles[0].initialize(&mut app)?;
            Ok(*app.world().resource::<SunLightData>())
        })();
        fs::remove_dir_all(&directory).unwrap();

        let sun = result.unwrap();
        assert_eq!(sun.direction, vec3([0.5, 0.8, 0.4]).normalize());
        assert_eq!(sun.color, Vec3::ONE);
    }
}

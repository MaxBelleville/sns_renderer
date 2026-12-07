use bevy::asset::AssetPath;
use bevy::prelude::Resource;
use serde::Deserialize;
use sns_asset_manager::prelude::AssetBundleNode;

const DEFAULT_DEFERRED_MESH_SHADER_PATH: &str = "embedded://sns_renderer/deferred_mesh.wesl";
const DEFAULT_FULLSCREEN_SHADER_PATH: &str = "embedded://sns_renderer/fullscreen.wesl";

/// Validated shader asset paths used by the renderer's built-in geometry and lighting pipelines.
///
/// Insert this resource before adding [`crate::RendererPlugins`] to configure the pipelines from an
/// asset bundle. When omitted, the renderer uses its embedded WESL shaders.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct RendererShaderSettings {
    deferred_mesh_shader_path: String,
    fullscreen_shader_path: String,
}

impl RendererShaderSettings {
    /// Builds validated renderer settings from the selected asset bundle.
    ///
    /// A bundle without settings uses the embedded shader paths. Supplied settings may override
    /// either path; unknown fields, malformed asset paths, and unsupported extensions are errors.
    pub fn from_bundle(bundle: &AssetBundleNode) -> Result<Self, String> {
        let bundle_settings = bundle.get_bundle().get_settings();
        let settings = match bundle_settings {
            Some(value) => value
                .clone()
                .into_rust::<RendererShaderSettingsFile>()
                .map_err(|error| {
                    format!(
                        "invalid renderer settings in bundle '{}': {error}",
                        bundle.get_bundle().get_namespace()
                    )
                })?
                .into(),
            None => Self::default(),
        };

        settings.validate().map_err(|error| {
            format!(
                "invalid renderer settings in bundle '{}': {error}",
                bundle.get_bundle().get_namespace()
            )
        })?;
        Ok(settings)
    }

    /// Returns the configured deferred-mesh shader asset path.
    pub fn deferred_mesh_shader_path(&self) -> &str {
        &self.deferred_mesh_shader_path
    }

    /// Returns the configured fullscreen-lighting shader asset path.
    pub fn fullscreen_shader_path(&self) -> &str {
        &self.fullscreen_shader_path
    }

    fn validate(&self) -> Result<(), String> {
        validate_shader_path("deferred_mesh_shader_path", &self.deferred_mesh_shader_path)?;
        validate_shader_path("fullscreen_shader_path", &self.fullscreen_shader_path)
    }
}

impl Default for RendererShaderSettings {
    fn default() -> Self {
        Self {
            deferred_mesh_shader_path: DEFAULT_DEFERRED_MESH_SHADER_PATH.to_owned(),
            fullscreen_shader_path: DEFAULT_FULLSCREEN_SHADER_PATH.to_owned(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RendererShaderSettingsFile {
    deferred_mesh_shader_path: String,
    fullscreen_shader_path: String,
}

impl Default for RendererShaderSettingsFile {
    fn default() -> Self {
        let defaults = RendererShaderSettings::default();
        Self {
            deferred_mesh_shader_path: defaults.deferred_mesh_shader_path,
            fullscreen_shader_path: defaults.fullscreen_shader_path,
        }
    }
}

impl From<RendererShaderSettingsFile> for RendererShaderSettings {
    fn from(file: RendererShaderSettingsFile) -> Self {
        Self {
            deferred_mesh_shader_path: file.deferred_mesh_shader_path,
            fullscreen_shader_path: file.fullscreen_shader_path,
        }
    }
}

fn validate_shader_path(setting: &str, path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err(format!("{setting} must not be empty"));
    }

    let asset_path = AssetPath::try_parse(path)
        .map_err(|error| format!("{setting} is not a valid asset path: {error}"))?;
    match asset_path.get_extension() {
        Some("wesl" | "wgsl") => Ok(()),
        Some(extension) => Err(format!(
            "{setting} must point to a .wesl or .wgsl shader, got .{extension}"
        )),
        None => Err(format!("{setting} must point to a .wesl or .wgsl shader")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ron::Value;

    fn settings_value(entries: &[(&str, &str)]) -> Value {
        let mut map = ron::value::Map::new();
        for (key, value) in entries {
            map.insert(*key, *value);
        }
        Value::Map(map)
    }

    #[test]
    fn missing_bundle_settings_use_embedded_shaders() {
        let settings = RendererShaderSettings::default();

        assert_eq!(
            settings.deferred_mesh_shader_path(),
            DEFAULT_DEFERRED_MESH_SHADER_PATH
        );
        assert_eq!(
            settings.fullscreen_shader_path(),
            DEFAULT_FULLSCREEN_SHADER_PATH
        );
    }

    #[test]
    fn partial_bundle_settings_override_only_the_selected_shader() {
        let file: RendererShaderSettingsFile =
            settings_value(&[("fullscreen_shader_path", "shaders/custom.wesl")])
                .into_rust()
                .unwrap();
        let settings: RendererShaderSettings = file.into();
        settings.validate().unwrap();

        assert_eq!(
            settings.deferred_mesh_shader_path(),
            DEFAULT_DEFERRED_MESH_SHADER_PATH
        );
        assert_eq!(settings.fullscreen_shader_path(), "shaders/custom.wesl");
    }

    #[test]
    fn invalid_shader_paths_are_rejected() {
        let settings = RendererShaderSettings {
            deferred_mesh_shader_path: "shaders/materials.png".to_owned(),
            ..RendererShaderSettings::default()
        };

        assert!(
            settings
                .validate()
                .unwrap_err()
                .contains("must point to a .wesl or .wgsl shader")
        );
    }

    #[test]
    fn empty_shader_paths_are_rejected() {
        let settings = RendererShaderSettings {
            fullscreen_shader_path: "  ".to_owned(),
            ..RendererShaderSettings::default()
        };

        assert!(
            settings
                .validate()
                .unwrap_err()
                .contains("fullscreen_shader_path must not be empty")
        );
    }

    #[test]
    fn unknown_bundle_settings_are_rejected() {
        let result = settings_value(&[("shader", "shaders/custom.wesl")])
            .into_rust::<RendererShaderSettingsFile>();

        assert!(result.is_err());
    }
}

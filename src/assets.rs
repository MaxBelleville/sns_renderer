use crate::RendererShaderSettings;
use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::prelude::*;
use std::path::{Path, PathBuf};

#[derive(Resource)]
struct RendererShaderModules {
    _bevy: Handle<Shader>,
    _share: Handle<Shader>,
    _consts: Handle<Shader>,
}

pub struct RendererAssetsPlugin;

impl Plugin for RendererAssetsPlugin {
    fn build(&self, app: &mut App) {
        let shader_settings = app
            .world()
            .get_resource::<RendererShaderSettings>()
            .cloned()
            .unwrap_or_default();
        app.insert_resource(shader_settings.clone());
        if let Some(render_app) = app.get_sub_app_mut(bevy::render::RenderApp) {
            render_app.insert_resource(shader_settings);
        }

        embed_shader(app, "bevy.wesl", include_bytes!("../shaders/bevy.wesl"));
        embed_shader(app, "share.wesl", include_bytes!("../shaders/share.wesl"));
        embed_shader(app, "consts.wesl", include_bytes!("../shaders/consts.wesl"));
        embed_shader(
            app,
            "deferred_mesh.wesl",
            include_bytes!("../shaders/deferred_mesh.wesl"),
        );
        embed_shader(
            app,
            "fullscreen.wesl",
            include_bytes!("../shaders/fullscreen.wesl"),
        );

        let asset_server = app.world().resource::<AssetServer>();
        app.insert_resource(RendererShaderModules {
            _bevy: asset_server.load("embedded://sns_renderer/bevy.wesl"),
            _share: asset_server.load("embedded://sns_renderer/share.wesl"),
            _consts: asset_server.load("embedded://sns_renderer/consts.wesl"),
        });
    }
}

fn embed_shader(app: &mut App, path: &str, bytes: &'static [u8]) {
    // Keep virtual paths aligned with the WESL package root, not the physical shader directory.
    let asset_path = Path::new("sns_renderer").join(path);
    let source_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("shaders")
        .join(path);
    app.world()
        .resource::<EmbeddedAssetRegistry>()
        .insert_asset(source_path, &asset_path, bytes);
}

//! CPU-side material and extraction for ordinary deferred meshes.

use bevy::prelude::*;
use bevy::render::Extract;
use bevy::render::render_resource::ShaderType;
use bevy_light::NotShadowReceiver;

/// Material for an ordinary mesh rendered by the deferred pipeline.
#[derive(Component, Clone, Copy, Debug)]
pub struct DeferredMaterial {
    /// Linear base color before deferred lighting.
    pub base_color: Color,
    /// Metallic response in the range 0 to 1.
    pub metallic: f32,
    /// Surface roughness in the range 0 to 1.
    pub roughness: f32,
    /// Whether this object receives shadows from the renderer's sun map.
    pub receive_shadow: bool,
}

impl DeferredMaterial {
    /// Creates a deferred material with an explicit shadow-reception setting.
    pub fn new(base_color: Color, metallic: f32, roughness: f32, receive_shadow: bool) -> Self {
        Self {
            base_color,
            metallic,
            roughness,
            receive_shadow,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ExtractedDeferredMesh {
    pub(crate) mesh: Handle<Mesh>,
    pub(crate) model: Mat4,
    pub(crate) material: DeferredMaterial,
}

#[derive(Resource, Default)]
pub(crate) struct ExtractedDeferredMeshes(pub(crate) Vec<ExtractedDeferredMesh>);

pub(crate) fn extract_deferred_meshes(
    mut commands: Commands,
    meshes: Extract<
        Query<(
            &Mesh3d,
            &GlobalTransform,
            &DeferredMaterial,
            Has<NotShadowReceiver>,
        )>,
    >,
) {
    let extracted = meshes
        .iter()
        .map(|(mesh, transform, material, not_shadow_receiver)| {
            let mut material = *material;
            material.receive_shadow &= !not_shadow_receiver;
            ExtractedDeferredMesh {
                mesh: mesh.0.clone(),
                model: transform.to_matrix(),
                material,
            }
        })
        .collect();
    commands.insert_resource(ExtractedDeferredMeshes(extracted));
}

#[derive(ShaderType, Clone, Copy, PartialEq)]
pub(crate) struct DeferredObject {
    pub(crate) model: Mat4,
    pub(crate) base_color: Vec4,
    /// x = roughness, y = metallic, z = receive-shadow flag, w = material kind.
    pub(crate) params: Vec4,
}

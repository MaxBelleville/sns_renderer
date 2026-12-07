import super::bevy::{view, VertexOutput, position_world_to_clip};

struct GBufferOutput {
    @location(0) albedo: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) material: vec4<f32>,
    @location(3) depth: vec4<f32>,
};

struct DeferredObject {
    model: mat4x4<f32>,
    base_color: vec4<f32>,
    params: vec4<f32>,
};

@group(3) @binding(1) var<uniform> object: DeferredObject;

@vertex
fn object_vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
) -> VertexOutput {
    let world = object.model * vec4<f32>(position, 1.0);
    var out: VertexOutput;
    out.world_position = world;
    out.world_normal = normalize((object.model * vec4<f32>(normal, 0.0)).xyz);
    out.position = position_world_to_clip(world.xyz);
    return out;
}

@fragment
fn object_fragment(mesh: VertexOutput) -> GBufferOutput {
    var out: GBufferOutput;
    out.albedo = vec4<f32>(object.base_color.rgb, 1.0);
    out.normal = vec4<f32>(normalize(mesh.world_normal), 0.0);
    out.material = object.params;
    out.depth = vec4<f32>(length(mesh.world_position.xyz - view.world_position), 0.0, 0.0, 0.0);
    return out;
}

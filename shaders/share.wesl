import super::bevy::{
    view,
    uv_to_ndc,
    position_ndc_to_view,
    direction_view_to_world,
};

struct GBufferSample {
    albedo: vec3<f32>,
    normal: vec3<f32>,
    material: vec4<f32>,
    depth: f32,
    coverage: f32,
};

struct GBufferOutput {
    @location(0) albedo: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) material: vec4<f32>,
    @location(3) depth: vec4<f32>,
};

struct Ray {
    origin: vec3<f32>,
    dir: vec3<f32>,
}

fn read_gbuffer(
    albedo: texture_2d<f32>,
    normal: texture_2d<f32>,
    material: texture_2d<f32>,
    depth: texture_2d<f32>,
    pixel: vec2<i32>,
) -> GBufferSample {
    var sample: GBufferSample;
    let albedo_sample = textureLoad(albedo, pixel, 0);
    sample.albedo = albedo_sample.rgb;
    sample.normal = textureLoad(normal, pixel, 0).xyz;
    sample.material = textureLoad(material, pixel, 0);
    sample.depth = textureLoad(depth, pixel, 0).r;
    sample.coverage = albedo_sample.a;
    return sample;
}

fn ray_for_uv(uv: vec2<f32>) -> Ray {
    let ndc = uv_to_ndc(uv);
    var ray: Ray;
    if view.clip_from_view[3].w == 1.0 {
        let origin_h = view.world_from_clip * vec4<f32>(ndc, 1.0, 1.0);
        ray.origin = origin_h.xyz / origin_h.w;
        ray.dir = normalize(direction_view_to_world(vec3<f32>(0.0, 0.0, -1.0)));
    } else {
        ray.origin = view.world_position;
        ray.dir = normalize(direction_view_to_world(position_ndc_to_view(vec3<f32>(ndc, 1.0))));
    }
    return ray;
}

fn floor_div_i32(a: i32, b: i32) -> i32 {
    let m = a % b;
    return (a - m) / b + select(0, -1, (m != 0) && ((m < 0) != (b < 0)));
}
fn i32_to_u32(coord:vec3<i32>) -> vec3<u32> {
    return vec3<u32>(u32(coord.x), u32(coord.y), u32(coord.z));
}

fn u32_to_f32(coord:vec3<u32>) -> vec3<f32> {
    return vec3<f32>(f32(coord.x), f32(coord.y), f32(coord.z));
}

fn get_grid_idx(coord: vec3<u32>, scale: u32) -> u32 {
    return coord.x + coord.y * scale + coord.z * scale * scale;
}
struct Aabb {
    min: vec3<i32>,
    max: vec3<i32>,
};
fn get_aabb(min: vec3<i32>, max: vec3<i32>) -> Aabb {
	 var aabb: Aabb;
	 aabb.min = min;
	 aabb.max = max;
	 return aabb;
}

fn oob(voxel: vec3<i32>, bounds: Aabb) -> bool {
    return voxel.x < bounds.min.x || voxel.y < bounds.min.y || voxel.z < bounds.min.z
        || voxel.x >= bounds.max.x || voxel.y >= bounds.max.y || voxel.z >= bounds.max.z;
}

fn get_coord_scaled(coord: vec3<i32>, scale: i32) -> vec3<i32> {
    return vec3<i32>(
        floor_div_i32(coord.x, i32(scale)),
        floor_div_i32(coord.y, i32(scale)),
        floor_div_i32(coord.z, i32(scale)),
    );
}

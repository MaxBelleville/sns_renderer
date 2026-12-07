import super::share::{Ray, ray_for_uv, read_gbuffer, GBufferSample};
import super::bevy::{FullscreenVertexOutput, view};

struct SunLight {
    direction: vec3<f32>,
    _pad0: f32,
    color: vec3<f32>,
    _pad1: f32,
}

struct SunShadowUniform {
    clip_from_world: mat4x4<f32>,
}

struct PointLight {
    position: vec3<f32>,
    range: f32,
    color: vec3<f32>,
    _pad: f32,
}

struct FogParams {
    start: f32,
    end: f32,
    _pad: vec2<f32>,
}

struct EnvironmentLightingData {
    sky_lower: vec3<f32>,
    _pad0: f32,
    sky_upper: vec3<f32>,
    _pad1: f32,
    fog_lower: vec3<f32>,
    _pad2: f32,
    fog_upper: vec3<f32>,
    _pad3: f32,
    reflection_lower: vec3<f32>,
    _pad4: f32,
    reflection_upper: vec3<f32>,
    _pad5: f32,
    ambient_diffuse: vec3<f32>,
    _pad6: f32,
    ambient_metallic: vec3<f32>,
    _pad7: f32,
}

@group(1) @binding(0) var albedo_gbuffer: texture_2d<f32>;
@group(1) @binding(1) var normal_gbuffer: texture_2d<f32>;
@group(1) @binding(2) var material_gbuffer: texture_2d<f32>;
@group(1) @binding(3) var depth_gbuffer: texture_2d<f32>;

@group(2) @binding(0) var<uniform> sun: SunLight;
@group(2) @binding(1) var sun_shadow_map: texture_depth_2d;
@group(2) @binding(2) var sun_shadow_sampler: sampler_comparison;
@group(2) @binding(3) var<uniform> sun_shadow: SunShadowUniform;
@group(2) @binding(4) var<storage, read> point_lights: array<PointLight>;
@group(2) @binding(5) var<uniform> fog: FogParams;
@group(2) @binding(6) var<uniform> environment: EnvironmentLightingData;

fn sky_reflection(dir: vec3<f32>) -> vec3<f32> {
    return mix(environment.reflection_lower, environment.reflection_upper, 0.5 + 0.5 * dir.y);
}

fn sun_shadow_factor(world_position: vec3<f32>, ndotl: f32) -> f32 {
    if ndotl <= 0.0 {
        return 1.0;
    }

    let clip = sun_shadow.clip_from_world * vec4<f32>(world_position, 1.0);
    if clip.w <= 0.0 {
        return 1.0;
    }

    let ndc = clip.xyz / clip.w;
    if ndc.z < 0.0 || ndc.z > 1.0 {
        return 1.0;
    }

    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 {
        return 1.0;
    }

    let bias = 0.0006 + 0.0016 * (1.0 - ndotl);
    let reference = clamp(ndc.z - bias, 0.0, 1.0);
    let texel = 1.0 / 2048.0;
    var lit = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel;
            lit += textureSampleCompareLevel(
                sun_shadow_map,
                sun_shadow_sampler,
                uv + offset,
                reference,
            );
        }
    }
    return lit / 9.0;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let sample = read_gbuffer(
        albedo_gbuffer,
        normal_gbuffer,
        material_gbuffer,
        depth_gbuffer,
        pixel,
    );
    let albedo = sample.albedo;
    let normal_sample = sample.normal;
    let material = sample.material;
    let depth = sample.depth / max(sample.coverage, 0.25);
    let ray = ray_for_uv(in.uv);

    if depth <= 0.0 {
        let sky = mix(
            environment.sky_lower,
            environment.sky_upper,
            0.5 + 0.5 * ray.dir.y,
        );
        return vec4<f32>(sky, 1.0);
    }

    let normal = normalize(normal_sample.xyz);
    let world_position = ray.origin + ray.dir * depth;
    let light_dir = normalize(sun.direction);
    let view_dir = normalize(view.world_position - world_position);
    let ndotl = max(dot(normal, light_dir), 0.0);
    let kind = material.a;
    let shadow = select(1.0, sun_shadow_factor(world_position, ndotl), material.z > 0.5);
    var color: vec3<f32>;

    if kind < 0.5 {
        color = albedo * (environment.ambient_diffuse + ndotl * sun.color * shadow);
    } else if kind < 1.5 {
        let fuzz = clamp(material.r, 0.0, 1.0);
        let reflected = normalize(reflect(ray.dir, normal));
        let highlight = vec3<f32>(1.6)
            * pow(max(dot(reflected, light_dir), 0.0), mix(256.0, 8.0, fuzz));
        color = albedo * sky_reflection(reflected) + highlight * shadow;
    } else if kind < 2.5 {
        let ior = max(material.g, 1.0);
        let f0 = (ior - 1.0) / (ior + 1.0);
        let fresnel = clamp(
            f0 * f0 + (1.0 - f0 * f0) * pow(1.0 - max(dot(normal, view_dir), 0.0), 5.0),
            0.0,
            1.0,
        );
        let reflected = normalize(reflect(ray.dir, normal));
        let reflection = sky_reflection(reflected)
            + vec3<f32>(1.4) * pow(max(dot(reflected, light_dir), 0.0), 128.0) * shadow;
        let transmitted = albedo * (0.08 + ndotl * 0.35 * shadow);
        color = mix(transmitted, reflection, fresnel);
    } else {
        let roughness = clamp(material.r, 0.04, 1.0);
        let metallic = clamp(material.g, 0.0, 1.0);
        let diffuse = albedo * (1.0 - metallic)
            * (environment.ambient_metallic + ndotl * sun.color * shadow);
        let halfway = normalize(light_dir + view_dir);
        let shininess = mix(256.0, 8.0, roughness);
        let specular = vec3<f32>(0.9)
            * pow(max(dot(normal, halfway), 0.0), shininess)
            * ndotl
            * shadow
            * mix(0.04, 1.0, metallic);
        color = diffuse + specular;
    }

    var point_contrib = vec3<f32>(0.0);
    let point_count = arrayLength(&point_lights);
    for (var i = 0u; i < point_count; i = i + 1u) {
        let pl = point_lights[i];
        let to_light = pl.position - world_position;
        let dist = length(to_light);
        if dist > pl.range || dist < 1e-4 {
            continue;
        }
        let ldir = to_light / dist;
        var atten = 1.0 - dist / pl.range;
        atten = atten * atten / (1.0 + 0.05 * dist * dist);
        let ndotl_p = max(dot(normal, ldir), 0.0);
        point_contrib += pl.color * ndotl_p * atten;
    }
    color += albedo * point_contrib;

    let fog_color = mix(environment.fog_lower, environment.fog_upper, 0.5 + 0.5 * ray.dir.y);
    let fog_t = smoothstep(fog.start, fog.end, depth);
    color = mix(color, fog_color, fog_t);
    return vec4<f32>(color, 1.0);
}

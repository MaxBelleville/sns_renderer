# sns_renderer

Reusable opaque deferred-rendering core for Bevy 0.20 applications.

Add `sns_renderer::RendererPlugins` after `DefaultPlugins`. Attach
`DeferredMaterial` to ordinary `Mesh3d` entities to render them into the shared
G-buffer. Applications provide explicit `SunLightData`, `PointLightsData`, and
`FogParams` resources; the crate does not inspect application light entities or
derive fog from world-specific streaming settings.

Custom geometry producers use `GBufferPassSet::Producers` and
`GBufferTargets::views()` to write the same four color targets and reverse-Z
depth attachment as the built-in deferred-mesh producer. The core clears these
targets once before producers, then runs the fullscreen lighting composite.
Custom sun-shadow casters use `ShadowPassSet::Casters`; the core owns and clears
the comparison depth map and lighting samples it using
`SunShadowMap::clip_from_world`.

The G-buffer stores linear albedo plus MSAA coverage (`Rgba16Float`),
world-space normals (`Rgba16Float`), material response (`Rgba16Float`), and
positive linear camera distance (`R32Float`). All producers must use
`gbuffer_sample_count()`, preserve attachments, and depth-test with Bevy's
reverse-Z convention (`GreaterEqual`, clear `0.0`).

Generic Bevy-mesh and fullscreen-lighting WESL assets are embedded in the
crate. Application-specific geometry, storage layouts, surface generation,
and shadow-caster pipelines remain application-owned. This crate has no direct
`sns_brickhub` dependency.

To override the built-in shader asset paths, convert the selected
`AssetBundleNode` with `RendererShaderSettings::from_bundle` and insert the
result before adding `RendererPlugins`. The bundle may contain
`deferred_mesh_shader_path` and/or `fullscreen_shader_path` strings ending in
`.wesl` or `.wgsl`; omitted values retain the embedded defaults. Invalid paths
and unknown settings are reported as errors.

For example, a bundle's `settings` value may be:

```ron
(
    deferred_mesh_shader_path: "shaders/deferred_mesh.wesl",
    fullscreen_shader_path: "shaders/fullscreen.wesl",
)
```

The application owns registry initialization and explicitly selects a
`RendererEnvironmentProfile` asset before adding `RendererPlugins`. Profiles
configure the fog and sky gradients, reflection colors, initial sun inputs,
and ambient terms. Call `profile.initialize(&mut app)?` to seed
`EnvironmentLightingData` and the existing `SunLightData` and `FogParams`
resources. These remain runtime inputs: applications can keep updating sun
and fog dynamically, and can replace `EnvironmentLightingData` as needed.
The default profile preserves the current renderer appearance.

The renderer bundle settings configure only the core deferred-mesh and
fullscreen shader paths. BrickHub voxel, G-buffer, and shadow shader paths are
owned by the application adapter and are not moved into `sns_renderer`.

Executable G-buffer helpers stay in this crate's `share.wesl`. The file ends
with a commented producer template; implement application-specific shared
declarations in the application's `assets/shaders/share.wesl` and import them
from application shaders.

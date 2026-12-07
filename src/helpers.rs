//! Shared G-buffer target allocation and texture views.

use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor,
};
use bevy::render::renderer::RenderDevice;

pub(crate) fn gbuffer_samples() -> u32 {
    static SAMPLES: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *SAMPLES.get_or_init(|| {
        match std::env::var("SNS_MSAA")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
        {
            Some(1) => 1,
            Some(2) => 2,
            _ => 4,
        }
    })
}

#[derive(Resource, Default)]
/// Resizable render-world targets shared by all G-buffer producers.
pub struct GBufferTargets(Option<GBufferTextures>);

static GBUFFER_ID_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

struct MsaaTarget {
    _msaa: Option<Texture>,
    msaa_view: TextureView,
    _resolve: Texture,
    resolve_view: TextureView,
}

struct GBufferTextures {
    id: u64,
    size: UVec2,
    samples: u32,
    albedo: MsaaTarget,
    normal: MsaaTarget,
    material: MsaaTarget,
    linear_depth: MsaaTarget,
    depth_attachment: MsaaTarget,
}

/// A G-buffer color attachment exposed to producer plugins.
#[derive(Clone, Copy)]
pub struct GBufferColorTarget<'a> {
    /// Multisampled view to render into (or the resolved view when MSAA is off).
    pub view: &'a TextureView,
    /// Resolve view when multisampling is enabled.
    pub resolve_target: Option<&'a TextureView>,
    /// Single-sampled view consumed by lighting.
    pub resolved: &'a TextureView,
}

/// Views and sample count for the shared G-buffer of the current render view.
#[derive(Clone, Copy)]
pub struct GBufferViews<'a> {
    /// Linear base color and MSAA coverage.
    pub albedo: GBufferColorTarget<'a>,
    /// World-space surface normal.
    pub normal: GBufferColorTarget<'a>,
    /// Material response parameters.
    pub material: GBufferColorTarget<'a>,
    /// Positive linear camera distance in world units.
    pub linear_depth: GBufferColorTarget<'a>,
    /// Reverse-Z depth attachment shared by every G-buffer producer.
    pub depth_attachment: &'a TextureView,
    /// Number of samples used for the color and depth attachments.
    pub samples: u32,
}

impl GBufferTargets {
    /// Returns the currently allocated target views, if targets are ready.
    pub fn views(&self) -> Option<GBufferViews<'_>> {
        let targets = self.0.as_ref()?;
        Some(GBufferViews {
            albedo: targets.albedo.views(targets.samples),
            normal: targets.normal.views(targets.samples),
            material: targets.material.views(targets.samples),
            linear_depth: targets.linear_depth.views(targets.samples),
            depth_attachment: &targets.depth_attachment.msaa_view,
            samples: targets.samples,
        })
    }

    pub(crate) fn ensure(&mut self, render_device: &RenderDevice, size: UVec2) {
        if self.0.as_ref().map(|targets| targets.size) != Some(size) {
            self.0 = Some(GBufferTextures::new(render_device, size));
        }
    }

    pub(crate) fn id(&self) -> Option<u64> {
        self.0.as_ref().map(|targets| targets.id)
    }
}

impl MsaaTarget {
    fn new(
        render_device: &RenderDevice,
        label: &'static str,
        size: UVec2,
        format: TextureFormat,
        sampled: bool,
        samples: u32,
    ) -> Self {
        let resolve_usage = if format == CORE_3D_DEPTH_FORMAT {
            TextureUsages::RENDER_ATTACHMENT
        } else if sampled {
            TextureUsages::TEXTURE_BINDING
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::STORAGE_BINDING
        } else {
            TextureUsages::RENDER_ATTACHMENT
        };
        if samples <= 1 {
            let (texture, view) = create_texture(
                render_device,
                label,
                size,
                format,
                resolve_usage | TextureUsages::RENDER_ATTACHMENT,
                1,
            );
            return Self {
                _msaa: None,
                msaa_view: view.clone(),
                _resolve: texture,
                resolve_view: view,
            };
        }

        let (msaa, msaa_view) = create_texture(
            render_device,
            label,
            size,
            format,
            TextureUsages::RENDER_ATTACHMENT,
            samples,
        );
        let (resolve, resolve_view) =
            create_texture(render_device, label, size, format, resolve_usage, 1);
        Self {
            _msaa: Some(msaa),
            msaa_view,
            _resolve: resolve,
            resolve_view,
        }
    }

    fn views(&self, samples: u32) -> GBufferColorTarget<'_> {
        GBufferColorTarget {
            view: &self.msaa_view,
            resolve_target: (samples > 1).then_some(&self.resolve_view),
            resolved: &self.resolve_view,
        }
    }
}

impl GBufferTextures {
    fn new(render_device: &RenderDevice, size: UVec2) -> Self {
        let samples = gbuffer_samples();
        Self {
            id: GBUFFER_ID_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            size,
            samples,
            albedo: MsaaTarget::new(
                render_device,
                "gbuffer_albedo",
                size,
                TextureFormat::Rgba16Float,
                true,
                samples,
            ),
            normal: MsaaTarget::new(
                render_device,
                "gbuffer_normal",
                size,
                TextureFormat::Rgba16Float,
                true,
                samples,
            ),
            material: MsaaTarget::new(
                render_device,
                "gbuffer_material",
                size,
                TextureFormat::Rgba16Float,
                true,
                samples,
            ),
            linear_depth: MsaaTarget::new(
                render_device,
                "gbuffer_linear_depth",
                size,
                TextureFormat::R32Float,
                true,
                samples,
            ),
            depth_attachment: MsaaTarget::new(
                render_device,
                "gbuffer_depth_attachment",
                size,
                CORE_3D_DEPTH_FORMAT,
                false,
                samples,
            ),
        }
    }
}

pub(crate) fn create_texture(
    render_device: &RenderDevice,
    label: &'static str,
    size: UVec2,
    format: TextureFormat,
    usage: TextureUsages,
    sample_count: u32,
) -> (Texture, TextureView) {
    let texture = render_device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    });
    let view = texture.create_view(&TextureViewDescriptor::default());
    (texture, view)
}

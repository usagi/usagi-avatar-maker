//! The lit room that ordinary previews, album pictures and VRM thumbnails share.
//! It follows the page's day or night, and gives way when the studio asks for one colour or none.
use crate::skeleton::Skeleton;
use glam::{Mat4, Vec3};

/// Numbers of the uniform in `stage.wgsl`.
const NUMBERS: usize = 16 + 6 * 4 + BODIES * 4;
const BODIES: usize = 24;

pub(crate) struct Stage {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    pub(crate) day: bool,
}

/// Wall at the light, halfway and in the corners; light on the floor with its share; shade with its share.
const NIGHT: [[f32; 4]; 5] = [
    [0.475, 0.485, 0.655, 1.], [0.300, 0.310, 0.460, 1.], [0.150, 0.162, 0.290, 1.],
    [0.930, 0.830, 0.640, 0.30], [0.030, 0.030, 0.090, 0.92],
];
const DAY: [[f32; 4]; 5] = [
    [0.875, 0.850, 0.940, 1.], [0.765, 0.735, 0.860, 1.], [0.650, 0.615, 0.770, 1.],
    [1.000, 0.975, 0.915, 0.72], [0.235, 0.190, 0.330, 0.72],
];

/// Spheres that stand in for the posed body: the trunk, the head, the thighs and the four paws.
fn bodies(rig: &Skeleton, pose: &[Mat4]) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(BODIES);
    let mut add = |bone: usize, along: f32, radius: f32| {
        let b = &rig.bones[bone];
        let p: Vec3 = pose[bone].transform_point3(b.base.lerp(b.tip, along));
        // A sphere inside the body never reaches below the floor.
        out.push(p.extend(radius.min(p.y.max(0.03) * 1.15)).to_array());
    };
    for (bone, along) in [(0, 0.1), (0, 0.6), (1, 0.2), (1, 0.8)] { add(bone, along, 0.34); }
    add(3, 0.4, 0.20);
    for side in [6, 12] {
        add(side, 0.6, 0.17);
        for along in [0., 0.5, 1.] { add(side + 2, along, 0.075); }
        for along in [0., 0.8] { add(side + 5, along, 0.065); }
    }
    out
}

fn numbers(view_projection: Mat4, centre: Vec3, reach: f32, day: bool, bodies: &[[f32; 4]]) -> [f32; NUMBERS] {
    let mut out = [0.; NUMBERS];
    let [light, middle, corner, floor, shade] = if day { DAY } else { NIGHT };
    out[..16].copy_from_slice(&view_projection.inverse().to_cols_array());
    out[16..20].copy_from_slice(&[centre.x, centre.z, reach, floor[3]]);
    for (i, row) in [light, middle, corner, floor, shade].into_iter().enumerate() {
        out[20 + i * 4..24 + i * 4].copy_from_slice(&row);
    }
    for (i, body) in bodies.iter().take(BODIES).enumerate() {
        out[40 + i * 4..44 + i * 4].copy_from_slice(body);
    }
    out
}

impl Stage {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("stage"), source: wgpu::ShaderSource::Wgsl(include_str!("stage.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stage"), layout: None,
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: Default::default(), multisample: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus, depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always, stencil: Default::default(), bias: Default::default(),
            }),
            multiview: None, cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stage"), size: (NUMBERS * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stage"), layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        Self { pipeline, uniform, bindings, day: false }
    }

    pub(crate) fn place(&self, queue: &wgpu::Queue, view_projection: Mat4, rig: &Skeleton, pose: &[Mat4], centre: Vec3, reach: f32) {
        let row = numbers(view_projection, centre, reach, self.day, &bodies(rig, pose));
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&row));
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shade_stands_under_every_body_and_fits_the_uniform() {
        for species in crate::species::all() {
            let rig = crate::skeleton::Skeleton::new(&species.shape);
            let rest = vec![Mat4::IDENTITY; rig.bones.len()];
            let spheres = bodies(&rig, &rest);
            assert!(spheres.len() <= BODIES);
            // Each paw keeps light from the floor beneath it; none is sunk or floats off alone.
            assert!(spheres.iter().all(|s| s[3] > 0. && s[1].is_finite() && s[1] > -0.05), "{spheres:?}");
            assert!(spheres.iter().filter(|s| s[1] < 0.2).count() >= 6, "{spheres:?}");
            let row = numbers(Mat4::IDENTITY, Vec3::ZERO, 1., false, &spheres);
            assert_eq!(row[40..44], spheres[0]);
        }
    }
}

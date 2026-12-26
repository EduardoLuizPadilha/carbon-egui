//! Real wgpu rendering inside a Carbon viewport (custom `egui_wgpu` paint callback).
//! A lit-by-normal cube you can orbit (MMB / Alt+LMB), pan (Shift+MMB) and zoom (wheel), with Carbon HUD overlays.
//! Copy the `Cube*` pieces as the template for your own renderer. Run: `cargo run --release --example wgpu_viewport`.
use carbon_egui::app::{self, AppConfig};
use carbon_egui::prelude::*;
use eframe::egui_wgpu::{self, wgpu};
use wgpu::util::DeviceExt;

const SHADER: &str = r#"
struct U { mvp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VIn { @location(0) pos: vec3<f32>, @location(1) col: vec3<f32> };
struct VOut { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32> };
@vertex fn vs(v: VIn) -> VOut { var o: VOut; o.p = u.mvp * vec4<f32>(v.pos, 1.0); o.c = v.col; return o; }
@fragment fn fs(i: VOut) -> @location(0) vec4<f32> { return vec4<f32>(i.c, 1.0); }
"#;

type Mat4 = [[f32; 4]; 4];

fn mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 {
        for row in 0..4 {
            r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
        }
    }
    r
}

fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fovy * 0.5).tan();
    [[f / aspect, 0.0, 0.0, 0.0], [0.0, f, 0.0, 0.0], [0.0, 0.0, far / (near - far), -1.0], [0.0, 0.0, near * far / (near - far), 0.0]]
}

fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> Mat4 {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let f = norm(sub(target, eye));
    let s = norm(cross(f, up));
    let u = cross(s, f);
    [[s[0], u[0], -f[0], 0.0], [s[1], u[1], -f[1], 0.0], [s[2], u[2], -f[2], 0.0], [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0]]
}

/// GPU resources created once and stored in egui_wgpu's `callback_resources`.
struct CubeResources {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    vertices: wgpu::Buffer,
    count: u32,
}

impl CubeResources {
    fn new(rs: &egui_wgpu::RenderState) -> Self {
        let device = &rs.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("cube"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        // 6 faces * 2 triangles * 3 vertices, counter-clockwise, colored per face.
        let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
            ([0.0, 0.0, 1.0], [[-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]]),
            ([0.0, 0.0, 0.5], [[1.0, -1.0, -1.0], [-1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, -1.0]]),
            ([1.0, 0.2, 0.2], [[1.0, -1.0, 1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0]]),
            ([0.5, 0.1, 0.1], [[-1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0]]),
            ([0.2, 0.9, 0.3], [[-1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]]),
            ([0.1, 0.4, 0.15], [[-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, -1.0, 1.0], [-1.0, -1.0, 1.0]]),
        ];
        let cols = [[0.27, 0.54, 1.0], [0.1, 0.25, 0.6], [1.0, 0.35, 0.35], [0.6, 0.2, 0.2], [0.3, 0.85, 0.4], [0.15, 0.45, 0.2]];
        let mut verts: Vec<f32> = Vec::new();
        for (i, (_, q)) in faces.iter().enumerate() {
            for idx in [0, 1, 2, 0, 2, 3] {
                verts.extend_from_slice(&q[idx]);
                verts.extend_from_slice(&cols[i]);
            }
        }
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("cube_vb"), contents: bytemuck_cast(&verts), usage: wgpu::BufferUsages::VERTEX });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("cube_u"), size: 64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }] });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cube"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 24, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3] })],
            },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(rs.target_format.into())] }),
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self { pipeline, bind_group, uniform, vertices, count: (verts.len() / 6) as u32 }
    }
}

fn bytemuck_cast(v: &[f32]) -> &[u8] {
    // SAFETY-free alternative: f32 -> bytes via from_raw_parts is unsafe; use a copy instead.
    // (Leaked once at startup; negligible.)
    let bytes: Vec<u8> = v.iter().flat_map(|f| f.to_le_bytes()).collect();
    Box::leak(bytes.into_boxed_slice())
}

/// Per-frame callback: carries the camera matrix.
struct CubeCallback {
    mvp: Mat4,
}

impl egui_wgpu::CallbackTrait for CubeCallback {
    fn prepare(&self, _device: &wgpu::Device, queue: &wgpu::Queue, _screen: &egui_wgpu::ScreenDescriptor, _enc: &mut wgpu::CommandEncoder, res: &mut egui_wgpu::CallbackResources) -> Vec<wgpu::CommandBuffer> {
        if let Some(r) = res.get::<CubeResources>() {
            let flat: Vec<u8> = self.mvp.iter().flatten().flat_map(|f| f.to_le_bytes()).collect();
            queue.write_buffer(&r.uniform, 0, &flat);
        }
        Vec::new()
    }
    fn paint(&self, _info: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, res: &egui_wgpu::CallbackResources) {
        if let Some(r) = res.get::<CubeResources>() {
            pass.set_pipeline(&r.pipeline);
            pass.set_bind_group(0, &r.bind_group, &[]);
            pass.set_vertex_buffer(0, r.vertices.slice(..));
            pass.draw(0..r.count, 0..1);
        }
    }
}

pub struct Demo {
    yaw: f32,
    pitch: f32,
    dist: f32,
    time: f32,
    spin: bool,
}

impl Demo {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let rs = cc.wgpu_render_state.as_ref().expect("wgpu backend required");
        let res = CubeResources::new(rs);
        rs.renderer.write().callback_resources.insert(res);
        Self { yaw: 0.8, pitch: 0.5, dist: 6.0, time: 0.0, spin: true }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        shell::Header::new("Carbon", "wgpu viewport").show(ui, |_| {}, |_| {});
        egui::Panel::right("side").exact_size(300.0).frame(egui::Frame::new().fill(ui.carbon().t.layer_01).inner_margin(egui::Margin::same(16))).show(ui, |ui| {
            // The panel is filled with `layer-01`, so its content lives one layering level deeper.
            ui.with_layer(|ui| {
                text::section(ui, "Camera");
                ui.add_space(8.0);
                ui.add(Slider::new(&mut self.dist, 2.0..=20.0).label("Distance").id("dist"));
                ui.add(Toggle::new(&mut self.spin, "Auto-rotate"));
            });
        });
        shell::central(ui, |ui| {
            let out = Viewport::new("cube").show(ui);
            self.yaw -= out.input.orbit.x * 0.01;
            self.pitch = (self.pitch + out.input.orbit.y * 0.01).clamp(-1.5, 1.5);
            self.dist = (self.dist * (1.0 - out.input.zoom)).clamp(2.0, 20.0);
            if self.spin {
                self.time += ui.input(|i| i.stable_dt);
                ui.ctx().request_repaint();
            }
            let yaw = self.yaw + if self.spin { self.time * 0.4 } else { 0.0 };
            let eye = [self.dist * yaw.cos() * self.pitch.cos(), self.dist * self.pitch.sin(), self.dist * yaw.sin() * self.pitch.cos()];
            let aspect = out.rect.width() / out.rect.height().max(1.0);
            let mvp = mul(perspective(0.9, aspect, 0.1, 100.0), look_at(eye, [0.0; 3], [0.0, 1.0, 0.0]));
            viewport::paint_wgpu(ui, out.rect, CubeCallback { mvp });
            viewport::hud_text(ui.painter(), out.rect, egui::Align2::LEFT_TOP, "Perspective  |  wgpu");
            let fwd = [-eye[0], -eye[1], -eye[2]];
            let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
            let f = [fwd[0] / l, fwd[1] / l, fwd[2] / l];
            let right = [f[2], 0.0, -f[0]];
            let rl = (right[0] * right[0] + right[2] * right[2]).sqrt().max(1e-6);
            let r = [right[0] / rl, 0.0, right[2] / rl];
            let up = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
            viewport::axis_gizmo(ui.painter(), out.rect.right_top() + egui::vec2(-56.0, 56.0), 28.0, r, up, f);
        });
    }
}

#[allow(dead_code)]
fn main() -> eframe::Result {
    app::run(AppConfig::new("Carbon wgpu viewport").size(1200.0, 760.0), |cc| Ok(Box::new(Demo::new(cc))))
}

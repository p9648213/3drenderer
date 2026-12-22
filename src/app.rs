use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

use crate::canvas::Canvas;
use crate::mesh::Mesh;
use crate::triangle::Triangle;
use crate::vector::{
    Vec2, Vec3, vec3_cross, vec3_dot, vec3_rotate_x, vec3_rotate_y, vec3_rotate_z, vec3_sub,
};

const FPS: u64 = 120;
const FRAME_TARGET_TIME: time::Duration = time::Duration::from_millis(1000 / FPS);

#[derive(Debug, PartialEq)]
pub enum CullMethod {
    None,
    BackFace,
}

#[derive(Debug, PartialEq)]
pub enum RenderMethod {
    Wire,
    WireVertex,
    FillTriangle,
    FillTriangleWire,
}

#[derive(Debug)]
struct App {
    context: Context<OwnedDisplayHandle>,
    state: AppState,
    fov_factor: f32,
    camera_position: Vec3,
    previous_frame_time: time::Instant,
    mesh: Mesh,
    triangle_to_render: Vec<Triangle>,
    cull_method: CullMethod,
    render_method: RenderMethod,
}

#[derive(Debug)]
enum AppState {
    Initial,
    Running {
        window: Rc<Window>,
        surface: Surface<OwnedDisplayHandle, Rc<Window>>,
    },
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let AppState::Initial = self.state {
            let window_attrs = Window::default_attributes().with_maximized(true);
            let window = event_loop
                .create_window(window_attrs)
                .expect("failed creating window");
            let window = Rc::new(window);
            let mut surface =
                Surface::new(&self.context, window.clone()).expect("failed creating surface");

            let size = window.inner_size();
            if let (Some(width), Some(height)) =
                (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
            {
                surface.resize(width, height).unwrap();
            }

            self.state = AppState::Running { window, surface };
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let AppState::Running { window, .. } = &self.state {
            window.request_redraw();
            event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                self.previous_frame_time + FRAME_TARGET_TIME,
            ));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let window = match &self.state {
            AppState::Running { window, .. } => window.clone(),
            AppState::Initial => return,
        };

        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::KeyboardInput { event, .. } => match event.logical_key.as_ref() {
                Key::Named(NamedKey::Escape) => event_loop.exit(),
                Key::Character("1") => self.render_method = RenderMethod::WireVertex,
                Key::Character("2") => self.render_method = RenderMethod::Wire,
                Key::Character("3") => self.render_method = RenderMethod::FillTriangle,
                Key::Character("4") => self.render_method = RenderMethod::FillTriangleWire,
                Key::Character("c") => self.cull_method = CullMethod::BackFace,
                Key::Character("d") => self.cull_method = CullMethod::None,
                _ => {}
            },
            WindowEvent::Resized(size) => {
                if let AppState::Running { surface, .. } = &mut self.state
                    && let (Some(width), Some(height)) =
                        (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    surface.resize(width, height).unwrap();
                }
            }
            WindowEvent::RedrawRequested => {
                let size = window.inner_size();
                let width = size.width as usize;
                let height = size.height as usize;

                if width == 0 || height == 0 {
                    return;
                }

                self.update(width, height);
                self.render(width, height);
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            _ => {}
        }
    }
}

impl App {
    fn render(&mut self, width: usize, height: usize) {
        if let AppState::Running { surface, .. } = &mut self.state
            && let Ok(mut buffer) = surface.buffer_mut()
        {
            let mut canvas = Canvas::new(&mut buffer, width, height);
            canvas.clear(0xFF000000);
            canvas.draw_grid(0xFF333333);

            (0..self.triangle_to_render.len()).for_each(|i| {
                let triangle = &self.triangle_to_render[i];

                if self.render_method == RenderMethod::FillTriangle
                    || self.render_method == RenderMethod::FillTriangleWire
                {
                    canvas.draw_filled_triangle(
                        triangle.point[0].x as i32,
                        triangle.point[0].y as i32,
                        triangle.point[1].x as i32,
                        triangle.point[1].y as i32,
                        triangle.point[2].x as i32,
                        triangle.point[2].y as i32,
                        triangle.color,
                    );
                }

                if self.render_method == RenderMethod::Wire
                    || self.render_method == RenderMethod::WireVertex
                    || self.render_method == RenderMethod::FillTriangleWire
                {
                    canvas.draw_triangle(
                        triangle.point[0].x as i32,
                        triangle.point[0].y as i32,
                        triangle.point[1].x as i32,
                        triangle.point[1].y as i32,
                        triangle.point[2].x as i32,
                        triangle.point[2].y as i32,
                        0xFFFFFFFF,
                    );
                }

                if self.render_method == RenderMethod::WireVertex {
                    canvas.draw_rect(
                        triangle.point[0].x as usize - 3,
                        triangle.point[0].y as usize - 3,
                        6,
                        6,
                        0xFFFF9D9C,
                    );
                    canvas.draw_rect(
                        triangle.point[1].x as usize - 3,
                        triangle.point[1].y as usize - 3,
                        6,
                        6,
                        0xFFFF9D9C,
                    );
                    canvas.draw_rect(
                        triangle.point[2].x as usize - 3,
                        triangle.point[2].y as usize - 3,
                        6,
                        6,
                        0xFFFF9D9C,
                    );
                }
            });

            let _ = buffer.present();
        }
    }

    fn update(&mut self, width: usize, height: usize) {
        let now = time::Instant::now();

        if now - self.previous_frame_time < FRAME_TARGET_TIME {
            return;
        }

        self.previous_frame_time = now;

        self.triangle_to_render = Vec::new();

        self.mesh.rotation.x += 0.01;
        self.mesh.rotation.y += 0.01;
        self.mesh.rotation.z += 0.01;

        for i in 0..self.mesh.faces.len() {
            let mesh_face = &self.mesh.faces[i];

            let mut face_vertices: [Vec3; 3] = [Vec3::default(), Vec3::default(), Vec3::default()];

            face_vertices[0] = self.mesh.vertices[(mesh_face.a - 1) as usize];
            face_vertices[1] = self.mesh.vertices[(mesh_face.b - 1) as usize];
            face_vertices[2] = self.mesh.vertices[(mesh_face.c - 1) as usize];

            let mut transformed_vertices: [Vec3; 3] =
                [Vec3::default(), Vec3::default(), Vec3::default()];

            // Apply transformation
            (0..3).for_each(|j| {
                let mut transformed_vertex = face_vertices[j];

                transformed_vertex = vec3_rotate_x(transformed_vertex, self.mesh.rotation.x);
                transformed_vertex = vec3_rotate_y(transformed_vertex, self.mesh.rotation.y);
                transformed_vertex = vec3_rotate_z(transformed_vertex, self.mesh.rotation.z);

                transformed_vertex.z += -5.0;

                transformed_vertices[j] = transformed_vertex;
            });

            // Backface culling
            if self.cull_method == CullMethod::BackFace {
                let vector_a = transformed_vertices[0];
                let vector_b = transformed_vertices[1];
                let vector_c = transformed_vertices[2];

                let vector_ab = vec3_sub(vector_b, vector_a);
                let vector_ac = vec3_sub(vector_c, vector_a);

                let normal = vec3_cross(vector_ab, vector_ac);

                let camera_ray = vec3_sub(self.camera_position, vector_a);

                let dot_normal_camera = vec3_dot(normal, camera_ray);

                if dot_normal_camera < 0.0 {
                    continue;
                }
            }

            // Projection
            let mut projected_points: [Vec2; 3] =
                [Vec2::default(), Vec2::default(), Vec2::default()];

            (0..3).for_each(|j| {
                projected_points[j] = self.perspective_project(transformed_vertices[j]);

                projected_points[j].x += width as f32 / 2.0;
                projected_points[j].y += height as f32 / 2.0;
            });

            // Calculate the average depth for each face based on the vertices after transformation
            let avg_depth =
                (transformed_vertices[0].z + transformed_vertices[1].z + transformed_vertices[2].z)
                    / 3.0;

            let projected_triangle = Triangle {
                point: [
                    Vec2 {
                        x: projected_points[0].x,
                        y: projected_points[0].y,
                    },
                    Vec2 {
                        x: projected_points[1].x,
                        y: projected_points[1].y,
                    },
                    Vec2 {
                        x: projected_points[2].x,
                        y: projected_points[2].y,
                    },
                ],
                color: mesh_face.color,
                avg_depth,
            };

            self.triangle_to_render.push(projected_triangle);
        }

        // Sort the triangles to render by their avg_depth
        for i in 0..self.triangle_to_render.len() {
            for j in i..self.triangle_to_render.len() {
                if self.triangle_to_render[i].avg_depth > self.triangle_to_render[j].avg_depth {
                    self.triangle_to_render.swap(i, j);
                }
            }
        }
    }

    fn perspective_project(&self, point: Vec3) -> Vec2 {
        Vec2 {
            x: self.fov_factor * (point.x / point.z),
            y: self.fov_factor * (point.y / point.z),
        }
    }

    fn _orthographic_project(&self, point: Vec3) -> Vec2 {
        Vec2 {
            x: self.fov_factor * point.x,
            y: self.fov_factor * point.y,
        }
    }
}

#[rustfmt::skip]
pub fn run_event_loop() {
    let event_loop = EventLoop::new().unwrap();
    let context = Context::new(event_loop.owned_display_handle()).unwrap();

    let mut app = App {
        context,
        state: AppState::Initial,
        fov_factor: 640.0,
        camera_position: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        previous_frame_time: std::time::Instant::now(),
        mesh: Mesh::default(),
        triangle_to_render: Vec::new(),
        render_method: RenderMethod::Wire,
        cull_method: CullMethod::BackFace
    };

    // app.mesh.load_obj_file_data(Path::new("assets/cube.obj"));
    app.mesh.load_cube_mesh_data();

    event_loop.run_app(&mut app).unwrap();
}

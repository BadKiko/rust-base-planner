use macroquad::prelude::*;

pub struct CameraController {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl CameraController {
    pub fn new() -> Self {
        Self {
            yaw: 0.5,
            pitch: 0.8,
            distance: 25.0,
            target: Vec3::ZERO,
        }
    }

    pub fn get_camera(&self) -> Camera3D {
        let eye = self.target + Vec3::new(
            self.distance * self.pitch.cos() * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * self.pitch.cos() * self.yaw.cos(),
        );

        Camera3D {
            position: eye,
            target: self.target,
            up: Vec3::Y,
            fovy: 45.0,
            aspect: None,
            projection: Projection::Perspective,
            render_target: None,
            viewport: None,
        }
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.01;
        self.pitch = (self.pitch - dy * 0.01).clamp(0.1, 1.5);
    }

    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance - delta * 2.0).clamp(5.0, 100.0);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let right = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
        let forward = Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
        self.target += right * dx * 0.05 + forward * dy * 0.05;
    }

    pub fn get_ground_intersection(&self) -> Option<Vec3> {
        let (mx, my) = mouse_position();
        let camera = self.get_camera();
        
        let ndc_x = (mx / screen_width()) * 2.0 - 1.0;
        let ndc_y = 1.0 - (my / screen_height()) * 2.0;

        let aspect = screen_width() / screen_height();
        let fov_rad = camera.fovy.to_radians();
        let tan_fov = (fov_rad / 2.0).tan();

        let forward = (camera.target - camera.position).normalize();
        let right = forward.cross(camera.up).normalize();
        let up = right.cross(forward);

        let ray_dir = (forward + right * ndc_x * tan_fov * aspect + up * ndc_y * tan_fov).normalize();

        if ray_dir.y.abs() < 0.001 {
            return None;
        }

        let t = -camera.position.y / ray_dir.y;
        if t < 0.0 {
            return None;
        }

        Some(camera.position + ray_dir * t)
    }

    pub fn get_ray_plane_intersection(&self, plane_y: f32) -> Option<Vec3> {
        let (mx, my) = mouse_position();
        let camera = self.get_camera();
        
        let ndc_x = (mx / screen_width()) * 2.0 - 1.0;
        let ndc_y = 1.0 - (my / screen_height()) * 2.0;

        let aspect = screen_width() / screen_height();
        let fov_rad = camera.fovy.to_radians();
        let tan_fov = (fov_rad / 2.0).tan();

        let forward = (camera.target - camera.position).normalize();
        let right = forward.cross(camera.up).normalize();
        let up = right.cross(forward);

        let ray_dir = (forward + right * ndc_x * tan_fov * aspect + up * ndc_y * tan_fov).normalize();

        if ray_dir.y.abs() < 0.001 {
            return None;
        }

        let t = (plane_y - camera.position.y) / ray_dir.y;
        if t < 0.0 {
            return None;
        }

        Some(camera.position + ray_dir * t)
    }
}

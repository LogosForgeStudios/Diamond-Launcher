use crate::culling_and_atmosphere::Frustum;

#[derive(Debug, Clone, Copy)]
pub struct CameraState {
    pub position: [f64; 3],
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub fov_y_deg: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            position: [0.5, 81.62, 0.5],
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            fov_y_deg: 70.0,
            aspect: 16.0 / 9.0,
            near: 0.05,
            far: 256.0,
        }
    }
}

impl CameraState {
    pub fn forward(&self) -> [f32; 3] {
        let yaw = self.yaw_deg.to_radians();
        let pitch = self.pitch_deg.to_radians();
        let cp = pitch.cos();
        [-yaw.sin() * cp, -pitch.sin(), yaw.cos() * cp]
    }

    pub fn reversed_z_perspective(&self) -> [[f32; 4]; 4] {
        let f = 1.0 / (0.5 * self.fov_y_deg.to_radians()).tan();
        let n = self.near.max(0.01);
        let far = self.far.max(n + 1.0);
        let a = n / (far - n);
        let b = (far * n) / (far - n);
        [
            [f / self.aspect.max(0.1), 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, a, -1.0],
            [0.0, 0.0, b, 0.0],
        ]
    }

    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        let f = normalize3(self.forward());
        let up_world = [0.0f32, 1.0, 0.0];
        let s = normalize3(cross3(f, up_world));
        let u = cross3(s, f);
        let px = self.position[0] as f32;
        let py = self.position[1] as f32;
        let pz = self.position[2] as f32;
        [
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot3(s, [px, py, pz]), -dot3(u, [px, py, pz]), dot3(f, [px, py, pz]), 1.0],
        ]
    }

    pub fn view_proj_matrix(&self) -> [[f32; 4]; 4] {
        mul_mat4(self.reversed_z_perspective(), self.view_matrix())
    }

    pub fn extract_frustum(&self) -> Frustum {
        Frustum::from_view_proj(self.view_proj_matrix())
    }
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = dot3(v, v).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

pub fn mul_mat4(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = a[0][row] * b[col][0]
                + a[1][row] * b[col][1]
                + a[2][row] * b[col][2]
                + a[3][row] * b[col][3];
        }
    }
    out
}

pub fn mul_mat4_vec4(m: [[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0] * v[3],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1] * v[3],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2] * v[3],
        m[0][3] * v[0] + m[1][3] * v[1] + m[2][3] * v[2] + m[3][3] * v[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_z_maps_near_to_1_and_far_to_0_and_culls_behind_camera() {
        let cam = CameraState {
            position: [0.0, 64.0, 0.0],
            yaw_deg: 0.0,
            pitch_deg: 0.0,
            fov_y_deg: 70.0,
            aspect: 16.0 / 9.0,
            near: 0.05,
            far: 256.0,
        };
        let proj = cam.reversed_z_perspective();
        let near_clip = mul_mat4_vec4(proj, [0.0, 0.0, -cam.near, 1.0]);
        let far_clip = mul_mat4_vec4(proj, [0.0, 0.0, -cam.far, 1.0]);
        let near_ndc = near_clip[2] / near_clip[3];
        let far_ndc = far_clip[2] / far_clip[3];
        assert!((near_ndc - 1.0).abs() < 1e-4, "near_ndc={near_ndc}");
        assert!(far_ndc.abs() < 1e-4, "far_ndc={far_ndc}");

        let frustum = cam.extract_frustum();
        assert!(frustum.intersects_aabb([-8.0, 56.0, 16.0], [8.0, 72.0, 32.0]));
        assert!(!frustum.intersects_aabb([-8.0, 56.0, -48.0], [8.0, 72.0, -32.0]));
    }
}

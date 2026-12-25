use mc264_core::Vec3;

pub const ELYTRA_GRAVITY: f64 = 0.08;

pub fn tick_elytra_flight(velocity: Vec3, yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let pitch_rad = (pitch_deg as f64).to_radians();
    let yaw_rad = (yaw_deg as f64).to_radians();
    let look_x = -yaw_rad.sin() * pitch_rad.cos();
    let look_y = -pitch_rad.sin();
    let look_z = yaw_rad.cos() * pitch_rad.cos();

    let horiz_look = (look_x * look_x + look_z * look_z).sqrt();
    let horiz_speed = (velocity.x * velocity.x + velocity.z * velocity.z).sqrt();
    let cos_pitch = pitch_rad.cos();
    let cos_pitch_sq = cos_pitch * cos_pitch;

    let mut vx = velocity.x;
    let mut vy = velocity.y + ELYTRA_GRAVITY * (-1.0 + cos_pitch_sq * 0.75);
    let mut vz = velocity.z;

    if vy < 0.0 && horiz_look > 0.0 {
        let lift = vy * -0.1 * cos_pitch_sq;
        vx += look_x * lift / horiz_look;
        vy += lift;
        vz += look_z * lift / horiz_look;
    }

    if pitch_rad < 0.0 && horiz_look > 0.0 {
        let accel = horiz_speed * -pitch_rad.sin() * 0.04;
        vx += -look_x * accel / horiz_look;
        vy += accel * 3.2;
        vz += -look_z * accel / horiz_look;
    }

    if horiz_look > 0.0 {
        vx += (look_x / horiz_look * horiz_speed - vx) * 0.1;
        vz += (look_z / horiz_look * horiz_speed - vz) * 0.1;
    }

    let _ = look_y;
    Vec3::new(vx * 0.99, vy * 0.98, vz * 0.99)
}

pub fn apply_firework_boost(velocity: Vec3, yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let pitch_rad = (pitch_deg as f64).to_radians();
    let yaw_rad = (yaw_deg as f64).to_radians();
    let lx = -yaw_rad.sin() * pitch_rad.cos();
    let ly = -pitch_rad.sin();
    let lz = yaw_rad.cos() * pitch_rad.cos();
    Vec3::new(
        velocity.x + lx * 0.1 + (lx * 1.5 - velocity.x) * 0.5,
        velocity.y + ly * 0.1 + (ly * 1.5 - velocity.y) * 0.5,
        velocity.z + lz * 0.1 + (lz * 1.5 - velocity.z) * 0.5,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elytra_dive_converts_fall_into_forward_speed_and_firework_boosts() {
        let dive = tick_elytra_flight(Vec3::new(0.0, -0.5, 0.2), 0.0, 20.0);
        assert!(dive.z > 0.2, "diving should convert descent into forward speed");
        let boosted = apply_firework_boost(dive, 0.0, 0.0);
        assert!(boosted.z > dive.z + 0.5);
    }
}

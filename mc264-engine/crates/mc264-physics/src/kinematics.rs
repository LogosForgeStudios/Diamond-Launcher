use crate::pose::{EntityDimensions, Pose};
use mc264_core::Vec3;

pub const GRAVITY: f64 = 0.08;
pub const JUMP_VELOCITY: f64 = 0.42;
pub const AIR_DRAG_Y: f64 = 0.98;
pub const AIR_DRAG_XZ: f64 = 0.91;

pub const BLOCK_FRICTION_STANDARD: f64 = 0.6;
pub const BLOCK_FRICTION_SLIME: f64 = 0.8;
pub const BLOCK_FRICTION_ICE: f64 = 0.98;
pub const BLOCK_FRICTION_BLUE_ICE: f64 = 0.989;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceKind {
    Standard,
    Slime,
    IceOrBrittleIce,
    BlueIce,
    PowderSnow,
}

impl SurfaceKind {
    pub const fn friction(self) -> f64 {
        match self {
            Self::Standard | Self::PowderSnow => BLOCK_FRICTION_STANDARD,
            Self::Slime => BLOCK_FRICTION_SLIME,
            Self::IceOrBrittleIce => BLOCK_FRICTION_ICE,
            Self::BlueIce => BLOCK_FRICTION_BLUE_ICE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlayerPhysicsState {
    pub pos: Vec3,
    pub vel: Vec3,
    pub pose: Pose,
    pub on_ground: bool,
    pub wearing_leather_boots: bool,
    pub step_height: f64,
    pub scale: f64,
}

impl Default for PlayerPhysicsState {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            pose: Pose::Standing,
            on_ground: true,
            wearing_leather_boots: false,
            step_height: 0.6,
            scale: 1.0,
        }
    }
}

impl PlayerPhysicsState {
    pub fn dimensions(&self) -> EntityDimensions {
        EntityDimensions::for_player(self.pose, self.scale)
    }

    pub fn can_walk_on_powder_snow(&self, fall_distance: f64) -> bool {
        self.wearing_leather_boots && fall_distance <= 2.5
    }

    pub fn tick_air_or_ground(&mut self, surface: SurfaceKind, jump: bool) {
        if jump && self.on_ground {
            self.vel.y = JUMP_VELOCITY;
            self.on_ground = false;
        }
        let horiz_drag = if self.on_ground {
            surface.friction() * AIR_DRAG_XZ
        } else {
            AIR_DRAG_XZ
        };
        self.vel.x *= horiz_drag;
        self.vel.z *= horiz_drag;
        if !self.on_ground {
            self.vel.y = (self.vel.y - GRAVITY) * AIR_DRAG_Y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::sweep_move_with_step;
    use mc264_core::Aabb;

    #[test]
    fn auto_steps_half_slab_and_respects_pose_dimensions() {
        let player = Aabb::new(0.0, 0.0, 0.0, 0.6, 1.8, 0.6);
        let slab = Aabb::new(0.7, 0.0, 0.0, 1.7, 0.5, 1.0);
        let res = sweep_move_with_step(player, Vec3::new(0.4, 0.0, 0.0), true, 0.6, &[slab]);
        assert!(res.stepped_up);
        assert!((res.applied.y - 0.5).abs() < 1e-6);

        let crouch = EntityDimensions::for_player(Pose::Crouching, 1.0);
        assert!((crouch.height - 1.5).abs() < 1e-9);
        assert!((crouch.eye_height - 1.27).abs() < 1e-9);
    }

    #[test]
    fn powder_snow_and_blue_ice_friction_match_26_4() {
        let mut p = PlayerPhysicsState::default();
        assert!(!p.can_walk_on_powder_snow(0.0));
        p.wearing_leather_boots = true;
        assert!(p.can_walk_on_powder_snow(2.5));
        assert!(!p.can_walk_on_powder_snow(2.6));
        assert!((SurfaceKind::BlueIce.friction() - 0.989).abs() < 1e-9);
        assert!((SurfaceKind::IceOrBrittleIce.friction() - 0.98).abs() < 1e-9);
    }
}

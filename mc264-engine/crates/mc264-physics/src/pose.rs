#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Pose {
    Standing = 0,
    FallFlying = 1,
    Sleeping = 2,
    Swimming = 3,
    SpinAttack = 4,
    Crouching = 5,
    LongJumping = 6,
    Dying = 7,
    Croaking = 8,
    UsingTongue = 9,
    Sitting = 10,
    Roaring = 11,
    Sniffing = 12,
    Emerging = 13,
    Digging = 14,
    Sliding = 15,
    Shooting = 16,
    Inhaling = 17,
}

impl Pose {
    pub const COUNT: usize = 18;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityDimensions {
    pub width: f64,
    pub height: f64,
    pub eye_height: f64,
}

impl EntityDimensions {
    pub fn for_player(pose: Pose, scale: f64) -> Self {
        let base = match pose {
            Pose::Standing => Self { width: 0.6, height: 1.8, eye_height: 1.62 },
            Pose::Crouching => Self { width: 0.6, height: 1.5, eye_height: 1.27 },
            Pose::Swimming | Pose::FallFlying | Pose::SpinAttack => {
                Self { width: 0.6, height: 0.6, eye_height: 0.4 }
            }
            Pose::Sleeping | Pose::Dying => Self { width: 0.2, height: 0.2, eye_height: 0.2 },
            _ => Self { width: 0.6, height: 1.8, eye_height: 1.62 },
        };
        Self {
            width: base.width * scale,
            height: base.height * scale,
            eye_height: base.eye_height * scale,
        }
    }
}

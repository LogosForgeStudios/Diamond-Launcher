use mc264_core::{Aabb, Vec3, math::EPSILON};

pub const MAX_BLOCK_ITERATIONS_ALONG_TRAVEL_PER_TICK: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionResult {
    pub applied: Vec3,
    pub on_ground: bool,
    pub horizontal_collision: bool,
    pub stepped_up: bool,
}

fn clip_x(obstacle: Aabb, moving: Aabb, dx: f64) -> f64 {
    if moving.max_y <= obstacle.min_y + EPSILON
        || moving.min_y >= obstacle.max_y - EPSILON
        || moving.max_z <= obstacle.min_z + EPSILON
        || moving.min_z >= obstacle.max_z - EPSILON
    {
        return dx;
    }
    if dx > 0.0 && moving.max_x <= obstacle.min_x + EPSILON {
        let d = obstacle.min_x - moving.max_x;
        if d < dx { return d; }
    } else if dx < 0.0 && moving.min_x >= obstacle.max_x - EPSILON {
        let d = obstacle.max_x - moving.min_x;
        if d > dx { return d; }
    }
    dx
}

fn clip_z(obstacle: Aabb, moving: Aabb, dz: f64) -> f64 {
    if moving.max_x <= obstacle.min_x + EPSILON
        || moving.min_x >= obstacle.max_x - EPSILON
        || moving.max_y <= obstacle.min_y + EPSILON
        || moving.min_y >= obstacle.max_y - EPSILON
    {
        return dz;
    }
    if dz > 0.0 && moving.max_z <= obstacle.min_z + EPSILON {
        let d = obstacle.min_z - moving.max_z;
        if d < dz { return d; }
    } else if dz < 0.0 && moving.min_z >= obstacle.max_z - EPSILON {
        let d = obstacle.max_z - moving.min_z;
        if d > dz { return d; }
    }
    dz
}

fn collide_axes(entity: Aabb, delta: Vec3, colliders: &[Aabb]) -> Vec3 {
    let mut b = entity;
    let mut dy = delta.y;
    for c in colliders {
        dy = c.clip_y(b, dy);
    }
    b = b.offset(0.0, dy, 0.0);

    let x_first = delta.x.abs() >= delta.z.abs();
    let (mut dx, mut dz) = (delta.x, delta.z);
    if x_first {
        for c in colliders { dx = clip_x(*c, b, dx); }
        b = b.offset(dx, 0.0, 0.0);
        for c in colliders { dz = clip_z(*c, b, dz); }
    } else {
        for c in colliders { dz = clip_z(*c, b, dz); }
        b = b.offset(0.0, 0.0, dz);
        for c in colliders { dx = clip_x(*c, b, dx); }
    }
    Vec3::new(dx, dy, dz)
}

pub fn sweep_move_with_step(
    entity: Aabb,
    delta: Vec3,
    on_ground: bool,
    step_height: f64,
    colliders: &[Aabb],
) -> CollisionResult {
    let base = collide_axes(entity, delta, colliders);
    let horiz_blocked = (base.x - delta.x).abs() > EPSILON || (base.z - delta.z).abs() > EPSILON;
    let landed = delta.y < 0.0 && (base.y - delta.y).abs() > EPSILON;

    if step_height > 0.0 && (on_ground || landed) && horiz_blocked {
        let up = collide_axes(entity, Vec3::new(0.0, step_height, 0.0), colliders);
        let lifted = entity.offset(0.0, up.y, 0.0);
        let horiz = collide_axes(lifted, Vec3::new(delta.x, 0.0, delta.z), colliders);
        let moved = lifted.offset(horiz.x, 0.0, horiz.z);
        let down = collide_axes(moved, Vec3::new(0.0, -up.y, 0.0), colliders);
        let step_total = Vec3::new(horiz.x, up.y + down.y, horiz.z);

        let base_horiz_sq = base.x * base.x + base.z * base.z;
        let step_horiz_sq = step_total.x * step_total.x + step_total.z * step_total.z;
        if step_horiz_sq > base_horiz_sq + EPSILON {
            return CollisionResult {
                applied: step_total,
                on_ground: true,
                horizontal_collision: (step_total.x - delta.x).abs() > EPSILON
                    || (step_total.z - delta.z).abs() > EPSILON,
                stepped_up: true,
            };
        }
    }

    CollisionResult {
        applied: base,
        on_ground: landed,
        horizontal_collision: horiz_blocked,
        stepped_up: false,
    }
}

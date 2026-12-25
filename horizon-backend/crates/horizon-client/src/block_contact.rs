//! Synchronous mod-block contacts and Minecraft 26.4 ("Deep Freeze")
//! `minecraft:brittle_ice` / `minecraft:icicle` contact handlers from the
//! server's simulation code.
use horizon_core::position::BlockPos;
use horizon_world::registry::BlockStateId;
use std::{
    cell::{Cell, RefCell},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

/// Canonical 26.4 `minecraft:brittle_ice` block ID.
pub const BRITTLE_ICE_BLOCK: &str = "minecraft:brittle_ice";

/// Canonical 26.4 `minecraft:icicle` block ID.
pub const ICICLE_BLOCK: &str = "minecraft:icicle";

/// Entities that can walk on `minecraft:brittle_ice` without cracking or shattering it.
pub const BRITTLE_ICE_SAFE_WALKERS: &[&str] = &["frostbite", "stray"];

/// Check whether `entity_kind` is immune to cracking `minecraft:brittle_ice`.
#[inline]
pub fn is_brittle_ice_safe_walker(entity_kind: &str) -> bool {
    let bare = entity_kind.strip_prefix("minecraft:").unwrap_or(entity_kind);
    BRITTLE_ICE_SAFE_WALKERS.contains(&bare)
}

/// Compute fall damage dealt to an entity landing on an upward `minecraft:icicle`
/// stalagmite (`(fall_distance + 2.0) * 2.0`, matching 26.4 Deep Freeze spec).
#[inline]
pub fn icicle_stalagmite_landing_damage(fall_distance: f64) -> f32 {
    if !fall_distance.is_finite() || fall_distance <= 0.0 {
        return 0.0;
    }
    ((fall_distance as f32) + 2.0) * 2.0
}

fn is_projectile_entity(entity_kind: &str) -> bool {
    let bare = entity_kind.strip_prefix("minecraft:").unwrap_or(entity_kind);
    matches!(
        bare,
        "arrow"
            | "spectral_arrow"
            | "trident"
            | "ice_ball"
            | "snowball"
            | "egg"
            | "wind_charge"
            | "breeze_wind_charge"
            | "fireball"
            | "small_fireball"
            | "dragon_fireball"
            | "wither_skull"
            | "llama_spit"
    )
}

/// Pending contact against a `minecraft:brittle_ice` block queued for the level's block tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrittleIceContact {
    pub position: BlockPos,
    pub entity: i32,
    pub fall_distance: Option<f64>,
}

/// Pending contact against a `minecraft:icicle` block queued for the level's block tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IcicleContact {
    pub position: BlockPos,
    pub entity: i32,
    pub projectile_hit: bool,
    pub fall_distance: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Contact<'a> {
    pub entity: i32,
    pub kind: &'a str,
    pub block: &'a str,
    pub state: BlockStateId,
    pub position: BlockPos,
}

#[derive(Clone, Copy, Debug)]
pub enum Event<'a> {
    StepOn(Contact<'a>),
    Inside(Contact<'a>),
    FallOn(Contact<'a>, f64),
}

pub static HOOK: OnceLock<fn(&str, Event<'_>, &mut f32)> = OnceLock::new();
/// Whether the loaded blocks hold one outside `minecraft:` (a content mod's).
/// Without one no contact can dispatch, so the item and projectile sweeps
/// skip their per-tick work: every item and thrown thing on a server would
/// otherwise sweep its blocks each tick for nothing.
static MOD_BLOCKS: AtomicBool = AtomicBool::new(false);

/// Called when the block tables load.
pub fn set_mod_blocks(any: bool) {
    MOD_BLOCKS.store(any, Ordering::Relaxed);
}
thread_local! {
    static LEVEL: Cell<Option<&'static str>> = const { Cell::new(None) };
    static PENDING_BRITTLE_ICE: RefCell<Vec<BrittleIceContact>> = const { RefCell::new(Vec::new()) };
    static PENDING_ICICLE: RefCell<Vec<IcicleContact>> = const { RefCell::new(Vec::new()) };
}

/// Drain all queued `minecraft:brittle_ice` contacts recorded on this thread since the last drain.
pub fn take_brittle_ice_contacts() -> Vec<BrittleIceContact> {
    PENDING_BRITTLE_ICE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

/// Drain all queued `minecraft:icicle` contacts recorded on this thread since the last drain.
pub fn take_icicle_contacts() -> Vec<IcicleContact> {
    PENDING_ICICLE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

/// The level this thread acts in (`in_level`), for a helper thread to act in it too.
pub fn current_level() -> Option<&'static str> {
    LEVEL.get()
}

/// Scope authority to this thread and restore it even on an error or panic.
/// Nested guest actions may temporarily enter a different dimension.
pub fn in_level<R>(dimension: Option<&'static str>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<&'static str>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LEVEL.set(self.0);
        }
    }
    let _restore = Restore(LEVEL.replace(dimension));
    f()
}

pub fn emit(event: Event<'_>) {
    dispatch(event, &mut 0.0);
}

/// The game's native trample hook (`native_trample`), set once by the game: dimension, entity
/// id, entity type, the farmland's position, the fall distance and cancel.
pub static TRAMPLE: OnceLock<fn(&str, i32, &str, [i32; 3], f64, &mut bool)> = OnceLock::new();

/// Whether the mods let `entity` (of type `kind`) trample the farmland at `position`.
pub fn trample_allowed(entity: i32, kind: &str, position: BlockPos, distance: f64) -> bool {
    let (Some(dimension), Some(hook)) = (LEVEL.get(), TRAMPLE.get()) else {
        return true;
    };
    let mut cancel = false;
    let at = [position.x, position.y, position.z];
    hook(dimension, entity, kind, at, distance, &mut cancel);
    !cancel
}

/// Damage is the calculated fall damage, before hurt handling and fall sounds.
pub fn fall(contact: Contact<'_>, distance: f64, mut damage: f32) -> f32 {
    dispatch(Event::FallOn(contact, distance), &mut damage);
    damage
}

fn handle_deep_freeze_contact(event: Event<'_>, damage: &mut f32) {
    let contact = match event {
        Event::StepOn(c) | Event::Inside(c) | Event::FallOn(c, _) => c,
    };
    let bare = contact.block.strip_prefix("minecraft:").unwrap_or(contact.block);
    match bare {
        "brittle_ice" => {
            if is_brittle_ice_safe_walker(contact.kind) {
                return;
            }
            match event {
                Event::StepOn(_) => {
                    PENDING_BRITTLE_ICE.with(|q| {
                        q.borrow_mut().push(BrittleIceContact {
                            position: contact.position,
                            entity: contact.entity,
                            fall_distance: None,
                        });
                    });
                }
                Event::FallOn(_, distance) => {
                    PENDING_BRITTLE_ICE.with(|q| {
                        q.borrow_mut().push(BrittleIceContact {
                            position: contact.position,
                            entity: contact.entity,
                            fall_distance: Some(distance),
                        });
                    });
                }
                Event::Inside(_) => {}
            }
        }
        "icicle" => match event {
            Event::FallOn(_, distance) => {
                let landing_damage = icicle_stalagmite_landing_damage(distance);
                if landing_damage > 0.0 {
                    *damage = (*damage).max(landing_damage);
                }
                PENDING_ICICLE.with(|q| {
                    q.borrow_mut().push(IcicleContact {
                        position: contact.position,
                        entity: contact.entity,
                        projectile_hit: false,
                        fall_distance: Some(distance),
                    });
                });
            }
            Event::Inside(_) if is_projectile_entity(contact.kind) => {
                PENDING_ICICLE.with(|q| {
                    q.borrow_mut().push(IcicleContact {
                        position: contact.position,
                        entity: contact.entity,
                        projectile_hit: true,
                        fall_distance: None,
                    });
                });
            }
            Event::StepOn(_) | Event::Inside(_) => {}
        },
        _ => {}
    }
}

fn dispatch(event: Event<'_>, damage: &mut f32) {
    handle_deep_freeze_contact(event, damage);
    let contact = match event {
        Event::StepOn(c) | Event::Inside(c) | Event::FallOn(c, _) => c,
    };
    if contact.block.starts_with("minecraft:") {
        return;
    }
    if let Some(dimension) = LEVEL.get()
        && let Some(hook) = HOOK.get()
    {
        let original = *damage;
        hook(dimension, event, damage);
        if !damage.is_finite() {
            *damage = original;
        }
        *damage = damage.max(0.0);
    }
}

/// Reuse the entity block sweep for item and projectile ticks without an effect collector.
pub fn swept_inside<'a>(
    entity: i32,
    kind: &str,
    from: horizon_core::geometry::Vec3,
    to: horizon_core::geometry::Vec3,
    bounds: horizon_core::geometry::Aabb,
    mut block: impl FnMut(BlockPos) -> (BlockStateId, &'a str),
) {
    if !MOD_BLOCKS.load(Ordering::Relaxed) || LEVEL.get().is_none() || HOOK.get().is_none() {
        return;
    }
    let bounds = bounds.deflate(horizon_core::geometry::Vec3::new(1e-5, 1e-5, 1e-5));
    let mut visited = std::collections::HashSet::new();
    let _ =
        horizon_core::geometry::sweep_intersected_blocks(from, to, bounds, 1_000_000, |p, step| {
            if step >= 16 {
                return false;
            }
            if visited.insert(p) {
                let (state, name) = block(p);
                emit(Event::Inside(Contact {
                    entity,
                    kind,
                    block: name,
                    state,
                    position: p,
                }));
            }
            true
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    thread_local! {
        static SEEN: Cell<usize> = const { Cell::new(0) };
    }
    fn hook(dimension: &str, event: Event<'_>, damage: &mut f32) {
        assert_eq!(dimension, "minecraft:the_nether");
        let c = match event {
            Event::FallOn(c, distance) => {
                assert_eq!(distance, 12.0);
                *damage = match *damage {
                    99.0 => f32::NAN,
                    98.0 => -1.0,
                    _ => *damage * 0.2,
                };
                c
            }
            Event::Inside(c) | Event::StepOn(c) => c,
        };
        assert_eq!(
            (c.entity, c.kind, c.state, c.position),
            (
                17,
                "minecraft:zombie",
                BlockStateId(9),
                BlockPos::new(1, 2, 3)
            )
        );
        SEEN.set(SEEN.get() + 1);
    }
    #[test]
    fn contacts_require_server_scope_and_mod_blocks_and_restore_nested_levels() {
        let _ = HOOK.set(hook);
        let c = Contact {
            entity: 17,
            kind: "minecraft:zombie",
            block: "test:hay",
            state: BlockStateId(9),
            position: BlockPos::new(1, 2, 3),
        };
        assert_eq!(fall(c, 12.0, 10.0), 10.0);
        in_level(Some("minecraft:the_nether"), || {
            emit(Event::StepOn(c));
            emit(Event::Inside(c));
            assert_eq!(fall(c, 12.0, 10.0), 2.0);
            in_level(None, || assert_eq!(fall(c, 12.0, 10.0), 10.0));
            assert_eq!(fall(c, 12.0, 0.0), 0.0);
            emit(Event::Inside(Contact {
                block: "minecraft:hay_block",
                ..c
            }));
        });
        assert_eq!(fall(c, 12.0, 10.0), 10.0);
        assert_eq!(SEEN.get(), 4);
        in_level(Some("minecraft:the_nether"), || {
            assert_eq!(fall(c, 12.0, 99.0), 99.0);
            assert_eq!(fall(c, 12.0, 98.0), 0.0);
            use horizon_core::geometry::{Aabb, Vec3};
            let to = Vec3::new(2.5, 2.0, 3.5);
            let bounds = Aabb::new(Vec3::new(2.25, 2.0, 3.25), Vec3::new(2.75, 2.5, 3.75));
            let block = |p| {
                (
                    BlockStateId(9),
                    if p == c.position {
                        "test:hay"
                    } else {
                        "minecraft:air"
                    },
                )
            };
            set_mod_blocks(true);
            swept_inside(17, c.kind, Vec3::new(0.5, 2.0, 3.5), to, bounds, block);
            assert_eq!(SEEN.get(), 7, "a block crossed mid-move is notified once");
            let at = Vec3::new(1.5, 2.0, 3.5);
            let bounds = bounds.move_by(Vec3::new(-1.0, 0.0, 0.0));
            swept_inside(17, c.kind, at, at, bounds, block);
            assert_eq!(SEEN.get(), 8, "stationary overlap still notifies");
        });
        let _ =
            std::panic::catch_unwind(|| in_level(Some("minecraft:the_nether"), || panic!("test")));
        assert_eq!(fall(c, 12.0, 10.0), 10.0);
    }

    #[test]
    fn brittle_ice_step_and_fall_contacts_respect_safe_walkers() {
        let _ = take_brittle_ice_contacts();
        let pos = BlockPos::new(4, 63, -2);
        let base = Contact {
            entity: 42,
            kind: "minecraft:player",
            block: BRITTLE_ICE_BLOCK,
            state: BlockStateId(100),
            position: pos,
        };

        // Frostbite and Stray walk safely on brittle ice without queuing crack contacts.
        emit(Event::StepOn(Contact {
            kind: "minecraft:frostbite",
            ..base
        }));
        emit(Event::StepOn(Contact {
            kind: "minecraft:stray",
            ..base
        }));
        assert!(take_brittle_ice_contacts().is_empty());

        // Player step and fall both queue contacts.
        emit(Event::StepOn(base));
        assert_eq!(fall(base, 4.0, 1.0), 1.0);
        let contacts = take_brittle_ice_contacts();
        assert_eq!(contacts.len(), 2);
        assert_eq!(contacts[0].position, pos);
        assert_eq!(contacts[0].fall_distance, None);
        assert_eq!(contacts[1].fall_distance, Some(4.0));
        assert!(take_brittle_ice_contacts().is_empty());
    }

    #[test]
    fn icicle_fall_damage_and_projectile_contacts() {
        let _ = take_icicle_contacts();
        let pos = BlockPos::new(7, 65, 9);
        let icicle = Contact {
            entity: 9,
            kind: "minecraft:player",
            block: ICICLE_BLOCK,
            state: BlockStateId(200),
            position: pos,
        };

        // Landing on a stalagmite icicle from 3 blocks deals (3 + 2) * 2 = 10.0 damage.
        assert_eq!(fall(icicle, 3.0, 0.0), 10.0);
        assert_eq!(fall(icicle, 0.0, 0.0), 0.0);

        // Projectile passing through an icicle queues a dislodge contact.
        emit(Event::Inside(Contact {
            kind: "minecraft:ice_ball",
            ..icicle
        }));
        // Non-projectile passing inside does not queue a projectile hit.
        emit(Event::Inside(icicle));

        let contacts = take_icicle_contacts();
        assert_eq!(contacts.len(), 3);
        assert!(!contacts[0].projectile_hit);
        assert_eq!(contacts[0].fall_distance, Some(3.0));
        assert!(contacts[2].projectile_hit);
    }
}

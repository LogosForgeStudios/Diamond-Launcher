use crate::effects::MobEffectInstance;
use hashbrown::HashMap;
use mc264_core::{Identifier, Vec3};
use mc264_physics::Pose;
use mc264_registry::TimelineDef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(pub u32);

#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub kind: Identifier,
    pub pos: Vec3,
    pub vel: Vec3,
    pub pose: Pose,
    pub health: f32,
    pub max_health: f32,
    pub freeze_ticks: u32,
    pub effects: Vec<MobEffectInstance>,
    pub is_baby: bool,
}

impl Entity {
    pub fn new(id: EntityId, kind: Identifier, pos: Vec3, max_health: f32) -> Self {
        Self {
            id,
            kind,
            pos,
            vel: Vec3::ZERO,
            pose: Pose::Standing,
            health: max_health,
            max_health,
            freeze_ticks: 0,
            effects: Vec::new(),
            is_baby: false,
        }
    }

    pub fn apply_damage(&mut self, amount: f32) -> bool {
        if amount <= 0.0 || self.health <= 0.0 {
            return false;
        }
        self.health = (self.health - amount).max(0.0);
        true
    }

    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }
}

#[derive(Debug, Default)]
pub struct EntityStore {
    next_id: u32,
    entities: HashMap<EntityId, Entity>,
}

impl EntityStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn(&mut self, kind: Identifier, pos: Vec3, max_health: f32) -> EntityId {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        self.entities
            .insert(id, Entity::new(id, kind, pos, max_health));
        id
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }

    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        self.entities.remove(&id)
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}

pub struct VillagerBrain;

impl VillagerBrain {
    pub fn scheduled_activity<'a>(
        schedule: &'a TimelineDef,
        day_tick: u64,
        is_baby: bool,
    ) -> Option<&'a str> {
        let track = if is_baby {
            "minecraft:gameplay/baby_villager_activity"
        } else {
            "minecraft:gameplay/villager_activity"
        };
        schedule
            .sample_discrete_track(track, day_tick)
            .and_then(|v| v.as_str())
    }
}

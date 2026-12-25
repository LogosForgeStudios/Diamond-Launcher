use crate::effects::{MobEffectId, apply_armor_reduction};

pub const INVULNERABLE_TICKS: u32 = 20;
pub const BASE_TICKS_REQUIRED_TO_FREEZE: u32 = 140;
pub const FREEZE_HURT_FREQUENCY: u32 = 40;
pub const FREEZING_EFFECT_DAMAGE: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    Generic,
    Melee,
    Projectile,
    Freeze,
    Fall,
    Magic,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CombatState {
    pub health: f32,
    pub max_health: f32,
    pub armor: f32,
    pub armor_toughness: f32,
    pub resistance_level: u8,
    pub protection_epf: u8,
    pub shield_blocking: bool,
    pub invuln_ticks: u32,
    pub last_hurt_damage: f32,
    pub frozen_ticks: u32,
    pub freeze_hurt_timer: u32,
}

impl CombatState {
    pub fn new(max_health: f32) -> Self {
        Self {
            health: max_health,
            max_health,
            ..Self::default()
        }
    }

    pub fn tick_invulnerability(&mut self) {
        self.invuln_ticks = self.invuln_ticks.saturating_sub(1);
        if self.invuln_ticks == 0 {
            self.last_hurt_damage = 0.0;
        }
    }

    pub fn hurt_server(&mut self, amount: f32, kind: DamageKind) -> f32 {
        if amount <= 0.0 || self.health <= 0.0 {
            return 0.0;
        }
        if self.shield_blocking && matches!(kind, DamageKind::Melee | DamageKind::Projectile) {
            return 0.0;
        }

        let effective_in = if self.invuln_ticks > 10 {
            if amount <= self.last_hurt_damage {
                return 0.0;
            }
            let delta = amount - self.last_hurt_damage;
            self.last_hurt_damage = amount;
            delta
        } else {
            self.invuln_ticks = INVULNERABLE_TICKS;
            self.last_hurt_damage = amount;
            amount
        };

        let mut dmg = match kind {
            DamageKind::Freeze | DamageKind::Fall | DamageKind::Magic => effective_in,
            _ => apply_armor_reduction(effective_in, self.armor, self.armor_toughness),
        };

        if self.resistance_level > 0 {
            let mult = (1.0 - 0.2 * (self.resistance_level.min(5) as f32)).max(0.0);
            dmg *= mult;
        }
        if self.protection_epf > 0 {
            let epf = self.protection_epf.min(20) as f32;
            dmg *= 1.0 - (epf / 25.0);
        }

        self.health = (self.health - dmg).max(0.0);
        dmg
    }

    pub fn tick_freezing_effect(&mut self, has_freezing_effect: bool, immune: bool) -> f32 {
        if immune {
            self.frozen_ticks = 0;
            self.freeze_hurt_timer = 0;
            return 0.0;
        }
        if has_freezing_effect {
            self.frozen_ticks = (self.frozen_ticks + 1).min(BASE_TICKS_REQUIRED_TO_FREEZE);
            if self.frozen_ticks >= BASE_TICKS_REQUIRED_TO_FREEZE {
                self.freeze_hurt_timer += 1;
                if self.freeze_hurt_timer >= FREEZE_HURT_FREQUENCY {
                    self.freeze_hurt_timer = 0;
                    return self.hurt_server(FREEZING_EFFECT_DAMAGE, DamageKind::Freeze);
                }
            }
        } else {
            self.frozen_ticks = self.frozen_ticks.saturating_sub(2);
            self.freeze_hurt_timer = 0;
        }
        0.0
    }
}

pub fn is_entity_immune_to_effect(entity_id: &str, effect: MobEffectId) -> bool {
    match effect {
        MobEffectId::Freezing => matches!(
            entity_id,
            "minecraft:frostbite" | "minecraft:stray" | "minecraft:snow_golem" | "minecraft:polar_bear"
        ),
        MobEffectId::Wither => matches!(entity_id, "minecraft:wither" | "minecraft:wither_skeleton"),
        MobEffectId::Poison => matches!(entity_id, "minecraft:spider" | "minecraft:cave_spider"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_pipeline_enforces_iframes_delta_override_and_shield_block() {
        let mut state = CombatState::new(20.0);
        let d1 = state.hurt_server(4.0, DamageKind::Melee);
        assert_eq!(d1, 4.0);
        assert_eq!(state.hurt_server(3.0, DamageKind::Melee), 0.0);
        let d2 = state.hurt_server(6.0, DamageKind::Melee);
        assert!((d2 - 2.0).abs() < 1e-5);

        state.shield_blocking = true;
        state.invuln_ticks = 0;
        assert_eq!(state.hurt_server(8.0, DamageKind::Projectile), 0.0);
    }

    #[test]
    fn freezing_effect_builds_140_ticks_and_deals_1_5_every_40_ticks() {
        let mut victim = CombatState::new(20.0);
        let mut total_dmg = 0.0;
        for _ in 0..(BASE_TICKS_REQUIRED_TO_FREEZE + FREEZE_HURT_FREQUENCY) {
            total_dmg += victim.tick_freezing_effect(true, false);
        }
        assert!((total_dmg - 1.5).abs() < 1e-5);
        assert!(is_entity_immune_to_effect("minecraft:frostbite", MobEffectId::Freezing));
    }
}

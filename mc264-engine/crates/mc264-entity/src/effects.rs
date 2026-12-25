#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MobEffectId {
    Speed,
    Slowness,
    Strength,
    Weakness,
    Regeneration,
    Resistance,
    FireResistance,
    WaterBreathing,
    Poison,
    Wither,
    DolphinsGrace,
    Freezing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MobEffectInstance {
    pub effect: MobEffectId,
    pub duration_ticks: u32,
    pub amplifier: u8,
}

impl MobEffectInstance {
    pub fn tick(&mut self) -> bool {
        if self.duration_ticks > 0 {
            self.duration_ticks -= 1;
        }
        self.duration_ticks > 0
    }
}

pub fn apply_armor_reduction(damage: f32, armor: f32, toughness: f32) -> f32 {
    let f = 2.0 + toughness / 4.0;
    let reduction = (armor - damage / f).clamp(armor * 0.2, 20.0);
    damage * (1.0 - reduction / 25.0)
}

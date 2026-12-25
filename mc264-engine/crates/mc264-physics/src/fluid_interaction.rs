use mc264_core::Vec3;
use mc264_registry::{Fluid, FluidId};

#[derive(Debug, Clone, Default)]
pub struct EntityFluidInteraction {
    pub water_height: f64,
    pub lava_height: f64,
    pub in_water: bool,
    pub in_lava: bool,
}

impl EntityFluidInteraction {
    pub fn update_submersion(&mut self, water_depth: f64, lava_depth: f64) {
        self.water_height = water_depth.max(0.0);
        self.lava_height = lava_depth.max(0.0);
        self.in_water = self.water_height > 0.0;
        self.in_lava = self.lava_height > 0.0;
    }

    pub fn apply_fluid_drag_and_flow(
        &self,
        velocity: Vec3,
        flow_dir: Vec3,
        is_nether: bool,
        depth_strider_level: u8,
        dolphins_grace: bool,
    ) -> Vec3 {
        if self.in_water {
            let mut drag = if dolphins_grace { 0.96 } else { Fluid::WATER.drag };
            let ds = (depth_strider_level.min(3) as f64) / 3.0;
            drag += (0.91 - drag) * ds;
            let scale = Fluid::WATER.flow_scale_overworld;
            return Vec3::new(
                (velocity.x + flow_dir.x * scale) * drag,
                (velocity.y + flow_dir.y * scale) * 0.8,
                (velocity.z + flow_dir.z * scale) * drag,
            );
        }
        if self.in_lava {
            let scale = if is_nether {
                Fluid::LAVA.flow_scale_nether
            } else {
                Fluid::LAVA.flow_scale_overworld
            };
            let drag = Fluid::LAVA.drag;
            return Vec3::new(
                (velocity.x + flow_dir.x * scale) * drag,
                (velocity.y + flow_dir.y * scale) * drag,
                (velocity.z + flow_dir.z * scale) * drag,
            );
        }
        velocity
    }

    pub fn fall_distance_multiplier(&self) -> f64 {
        if self.in_water {
            Fluid::WATER.fall_distance_multiplier
        } else if self.in_lava {
            Fluid::LAVA.fall_distance_multiplier
        } else {
            Fluid::EMPTY.fall_distance_multiplier
        }
    }

    pub fn active_fluid(&self) -> FluidId {
        if self.in_water {
            FluidId::Water
        } else if self.in_lava {
            FluidId::Lava
        } else {
            FluidId::Empty
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_and_lava_flow_drag_and_fall_multipliers_match_26_4() {
        let mut inter = EntityFluidInteraction::default();
        inter.update_submersion(0.8, 0.0);
        assert_eq!(inter.active_fluid(), FluidId::Water);
        assert_eq!(inter.fall_distance_multiplier(), 0.0);
        let v_water = inter.apply_fluid_drag_and_flow(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), false, 0, false);
        assert!((v_water.x - 0.014 * 0.8).abs() < 1e-9);

        let v_dolphin = inter.apply_fluid_drag_and_flow(Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO, false, 0, true);
        assert!((v_dolphin.x - 0.96).abs() < 1e-9);

        inter.update_submersion(0.0, 0.5);
        assert_eq!(inter.active_fluid(), FluidId::Lava);
        assert_eq!(inter.fall_distance_multiplier(), 0.5);
        let v_nether = inter.apply_fluid_drag_and_flow(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), true, 0, false);
        let v_overworld = inter.apply_fluid_drag_and_flow(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), false, 0, false);
        assert!(v_nether.x > v_overworld.x * 2.9);
    }
}

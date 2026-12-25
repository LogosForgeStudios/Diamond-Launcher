use mc264_core::Identifier;

pub const BUILTIN_FLUID_COUNT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FluidId {
    Empty = 0,
    Water = 1,
    Lava = 2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fluid {
    pub id: FluidId,
    pub drag: f64,
    pub flow_scale_overworld: f64,
    pub flow_scale_nether: f64,
    pub fall_distance_multiplier: f64,
}

impl Fluid {
    pub const EMPTY: Self = Self {
        id: FluidId::Empty,
        drag: 0.0,
        flow_scale_overworld: 0.0,
        flow_scale_nether: 0.0,
        fall_distance_multiplier: 1.0,
    };
    pub const WATER: Self = Self {
        id: FluidId::Water,
        drag: 0.8,
        flow_scale_overworld: 0.014,
        flow_scale_nether: 0.014,
        fall_distance_multiplier: 0.0,
    };
    pub const LAVA: Self = Self {
        id: FluidId::Lava,
        drag: 0.5,
        flow_scale_overworld: 0.0023333333333333335,
        flow_scale_nether: 0.007,
        fall_distance_multiplier: 0.5,
    };

    pub fn all() -> [Self; BUILTIN_FLUID_COUNT] {
        [Self::EMPTY, Self::WATER, Self::LAVA]
    }

    pub fn from_identifier(id: &Identifier) -> Option<Self> {
        if id.namespace() != "minecraft" {
            return None;
        }
        match id.path() {
            "empty" => Some(Self::EMPTY),
            "water" => Some(Self::WATER),
            "lava" => Some(Self::LAVA),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FluidState {
    pub fluid: FluidId,
    pub source: bool,
    pub level: u8,
    pub falling: bool,
}

impl FluidState {
    pub const EMPTY: Self = Self {
        fluid: FluidId::Empty,
        source: false,
        level: 0,
        falling: false,
    };

    pub const fn source(fluid: FluidId) -> Self {
        Self {
            fluid,
            source: true,
            level: 8,
            falling: false,
        }
    }

    pub const fn flowing(fluid: FluidId, level: u8, falling: bool) -> Self {
        Self {
            fluid,
            source: false,
            level,
            falling,
        }
    }

    pub const fn is_empty(self) -> bool {
        matches!(self.fluid, FluidId::Empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_26_4_three_entry_fluid_registry() {
        assert_eq!(Fluid::all().len(), 3);
        assert!(Fluid::from_identifier(&Identifier::vanilla("water").unwrap()).is_some());
        assert!(Fluid::from_identifier(&Identifier::vanilla("lava").unwrap()).is_some());
        assert!(Fluid::from_identifier(&Identifier::vanilla("empty").unwrap()).is_some());
        assert!(Fluid::from_identifier(&Identifier::vanilla("flowing_water").unwrap()).is_none());
        assert!(Fluid::from_identifier(&Identifier::vanilla("flowing_lava").unwrap()).is_none());
    }
}

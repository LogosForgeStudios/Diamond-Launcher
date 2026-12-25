pub mod static_registries;
pub use static_registries::{BlockRegistryEntry, BootstrappedStaticRegistries, ItemRegistryEntry};
pub mod catalog_26_4;
pub mod data_components;
pub mod dynamic;
pub mod fluid;
pub mod loader;
pub mod registry;
pub mod tags;

pub use catalog_26_4::{
    AdvancementDef, BlockTransformerDef, DEEP_FREEZE_NEW_BLOCKS, DEEP_FREEZE_STANDALONE_ITEMS,
    DeepFreezeBlockSpec, ToolKind, all_deep_freeze_item_ids, lookup_deep_freeze_block,
};
pub use data_components::{DataComponentPatch, PatchedDataComponentMap};
pub use dynamic::{
    BiomeDef, BlockSoundSetDef, DamageTypeDef, DimensionTypeDef, DispenseBehaviorStep,
    JukeboxSongDef, LootTableDef, RecipeDef, SulfurCubeArchetypeDef, TimelineDef,
};
pub use fluid::{Fluid, FluidId, FluidState, BUILTIN_FLUID_COUNT};
pub use loader::{Mc264DataPack, RegistryLoadError};
pub use registry::{Registry, RegistryTier};
pub use tags::{TagFile, TagRegistry};

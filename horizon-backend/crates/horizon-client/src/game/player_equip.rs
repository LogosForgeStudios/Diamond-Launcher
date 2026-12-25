//! `LivingEntity.onEquipItem` for players: the equip sound and the equip
//! game event when an armour or off-hand slot takes a different item, from
//! every path that calls it (use, the inventory menu, the creative screen,
//! the swap-hands key, dispensers), for the host and for LAN guests.
use super::{
    Game, equipment_modifier_applies, native_player_state::enforce_version_movement_rules,
};
use horizon_client::items::ItemStack;
use horizon_world::version_combat::{VersionCombatRules, VersionMovementRules};

/// The equipment slots `onEquipItem` can act on, as `EquipmentSlot` names:
/// the armour (`Player.doesEmitEquipEvent`: these emit the game event) and
/// the off hand.
const ARMOR: [&str; 4] = ["head", "chest", "legs", "feet"];
const OFFHAND: &str = "offhand";

fn is_shield_item(stack: &ItemStack) -> bool {
    matches!(&*stack.item, "minecraft:shield" | "shield")
}

fn is_elytra_item(stack: &ItemStack) -> bool {
    matches!(&*stack.item, "minecraft:elytra" | "elytra")
}

/// Whether equipping or activating `stack` in `slot` is allowed under the
/// active Minecraft version's combat and movement rules:
/// - `offhand` slot is disabled in `1.8.9` (`!combat.offhand_slot_enabled`).
/// - Shields are disabled in `1.8.9` (`!combat.shields_enabled`).
/// - Elytra is disabled in `1.8.9` (`!movement.elytra_enabled`).
fn equipment_slot_allowed(
    slot: &str,
    stack: Option<&ItemStack>,
    combat: &VersionCombatRules,
    movement: &VersionMovementRules,
) -> bool {
    if slot == OFFHAND && !combat.offhand_slot_enabled {
        return false;
    }
    if stack.is_some_and(is_shield_item) && !combat.shields_enabled {
        return false;
    }
    if stack.is_some_and(is_elytra_item) && !movement.elytra_enabled {
        return false;
    }
    true
}

/// `ItemStack.isSameItemSameComponents` over optional stacks.
fn same(a: Option<&ItemStack>, b: Option<&ItemStack>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.same_item_same_components(b),
        _ => false,
    }
}

impl Game<'_> {
    /// The armour (head first) and the off hand, in `EquipmentSlot` order of
    /// the inventory menu's slots.
    pub(super) fn player_equipment(&self) -> [Option<ItemStack>; 5] {
        let version = horizon_version::active_game_version();
        let combat = VersionCombatRules::for_version(version);
        let movement = VersionMovementRules::for_version(version);
        let [head, mut chest, legs, feet] = self.armor.clone();
        if !equipment_slot_allowed("chest", chest.as_ref(), &combat, &movement) {
            chest = None;
        }
        let offhand = if equipment_slot_allowed(OFFHAND, self.offhand.as_ref(), &combat, &movement)
        {
            self.offhand.clone()
        } else {
            None
        };
        [head, chest, legs, feet, offhand]
    }

    /// `onEquipItem` for every slot that changed since `before`: what the
    /// server does for the creative screen, which sends each changed slot
    /// (`handleSetCreativeModeSlot` sets it by player).
    pub(super) fn player_equipment_changed(&mut self, before: &[Option<ItemStack>; 5]) {
        let combat = VersionCombatRules::for_version(horizon_version::active_game_version());
        let after = self.player_equipment();
        for (i, slot) in ARMOR.into_iter().chain([OFFHAND]).enumerate() {
            if slot == OFFHAND && !combat.offhand_slot_enabled {
                continue;
            }
            self.player_on_equip(slot, before[i].as_ref(), after[i].as_ref());
        }
    }

    /// `LivingEntity.onEquipItem(slot, old, new)` for the player in place
    /// (the host, or a guest inside `as_guest`).
    pub(super) fn player_on_equip(
        &mut self,
        slot: &str,
        old: Option<&ItemStack>,
        new: Option<&ItemStack>,
    ) {
        let version = horizon_version::active_game_version();
        let combat = VersionCombatRules::for_version(version);
        let movement = VersionMovementRules::for_version(version);
        if !equipment_slot_allowed(slot, new, &combat, &movement) {
            return;
        }
        if !same(old, new) {
            self.player_equipped(slot, new);
        }
    }

    /// The body of `onEquipItem` once the item changed: the item's
    /// `Equippable.equipSound` when it is equipped in its own slot, and the
    /// `equip` / `unequip` game event for armour. Nothing on a client (the
    /// server plays it) or for a spectator. The player's `firstTick` never
    /// sees an equip here: loading a save sets the slots directly.
    pub(super) fn player_equipped(&mut self, slot: &str, new: Option<&ItemStack>) {
        if self.remote.is_some() || self.spectator() {
            return;
        }
        let version = horizon_version::active_game_version();
        let combat = VersionCombatRules::for_version(version);
        let movement = VersionMovementRules::for_version(version);
        if !equipment_slot_allowed(slot, new, &combat, &movement) {
            return;
        }
        self.native_on_equip(slot, new);
        let Some(at) = self.player.as_ref().map(|p| p.position) else {
            return;
        };
        let at = [at.x, at.y, at.z];
        let equippable = new.and_then(|stack| {
            let equippable = horizon_client::item_sync::equippable(stack, self.items())?;
            Some((
                equippable.slot == slot,
                horizon_client::item_sync::equip_sound(stack, self.items()),
            ))
        });
        if let Some((true, sound)) = &equippable {
            let sound = sound
                .as_deref()
                .unwrap_or("minecraft:item.armor.equip_generic");
            // Player.getSoundSource: PLAYERS.
            let players = horizon_client::settings::SOUND_SOURCES
                .iter()
                .position(|s| *s == "player")
                .unwrap_or(0);
            self.audio.play_on(players, sound, Some(at), 1.0, 1.0);
        }
        if ARMOR.contains(&slot) {
            let event = if equippable.is_some() {
                "minecraft:equip"
            } else {
                "minecraft:unequip"
            };
            let ctx = self.player_context(None);
            self.post_game_event(event, at, ctx);
        }
    }

    /// Equipment attribute modifiers (LivingEntity.collectEquipmentChanges).
    pub(super) fn apply_equipment(&mut self) {
        let version = horizon_version::active_game_version();
        let combat = VersionCombatRules::for_version(version);
        let movement = VersionMovementRules::for_version(version);
        let Some(player) = self.player.as_mut() else {
            return;
        };
        enforce_version_movement_rules(player, &movement);
        for (attribute, id) in std::mem::take(&mut self.applied_modifiers) {
            let _ = player.set_modifier_unclamped(&attribute, &id, 0.0, "add_value", false);
        }
        let slots = ["head", "chest", "legs", "feet"];
        let mut equipped: Vec<(Option<&ItemStack>, &str)> = self
            .armor
            .iter()
            .zip(slots)
            .map(|(s, n)| (s.as_ref(), n))
            .collect();
        equipped.push((self.inventory[self.selected].as_ref(), "mainhand"));
        if combat.offhand_slot_enabled {
            equipped.push((self.offhand.as_ref(), "offhand"));
        }
        for (stack, slot) in equipped {
            if !equipment_slot_allowed(slot, stack, &combat, &movement) {
                continue;
            }
            let Some(stack) = stack else {
                continue;
            };
            let modifiers = world_items!(self).attribute_modifiers(stack);
            for (attribute, id, amount, op, group) in &modifiers {
                if !equipment_modifier_applies(group, slot) {
                    continue;
                }
                if player
                    .set_modifier_unclamped(attribute, id, *amount, op, true)
                    .is_ok()
                {
                    self.applied_modifiers.push((attribute.clone(), id.clone()));
                }
            }
        }
        let _ = player.clamp_health_to_max();
        self.apply_enchantment_attributes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_version::GameVersion;

    #[test]
    fn offhand_shield_and_elytra_are_gated_on_1_8_9() {
        let combat = VersionCombatRules::for_version(GameVersion::V1_8_9);
        let movement = VersionMovementRules::for_version(GameVersion::V1_8_9);
        let shield = ItemStack::new("minecraft:shield", 1);
        let elytra = ItemStack::new("minecraft:elytra", 1);
        let sword = ItemStack::new("minecraft:diamond_sword", 1);
        let chestplate = ItemStack::new("minecraft:diamond_chestplate", 1);

        assert!(!equipment_slot_allowed(
            OFFHAND,
            Some(&sword),
            &combat,
            &movement
        ));
        assert!(!equipment_slot_allowed(OFFHAND, None, &combat, &movement));
        assert!(!equipment_slot_allowed(
            "mainhand",
            Some(&shield),
            &combat,
            &movement
        ));
        assert!(!equipment_slot_allowed(
            "chest",
            Some(&elytra),
            &combat,
            &movement
        ));
        assert!(equipment_slot_allowed(
            "mainhand",
            Some(&sword),
            &combat,
            &movement
        ));
        assert!(equipment_slot_allowed(
            "chest",
            Some(&chestplate),
            &combat,
            &movement
        ));
    }

    #[test]
    fn offhand_shield_and_elytra_are_enabled_on_1_12_2_and_newer() {
        let shield = ItemStack::new("minecraft:shield", 1);
        let elytra = ItemStack::new("minecraft:elytra", 1);

        for version in [
            GameVersion::V1_12_2,
            GameVersion::V1_16_5,
            GameVersion::V1_20_1,
            GameVersion::V1_21_4,
            GameVersion::V26_3,
            GameVersion::V26_4,
        ] {
            let combat = VersionCombatRules::for_version(version);
            let movement = VersionMovementRules::for_version(version);
            assert!(
                equipment_slot_allowed(OFFHAND, Some(&shield), &combat, &movement),
                "{version}"
            );
            assert!(
                equipment_slot_allowed("chest", Some(&elytra), &combat, &movement),
                "{version}"
            );
        }
    }
}

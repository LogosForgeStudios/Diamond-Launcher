pub mod workstations;
pub use workstations::{BrewingRecipe, WorkstationResult, brew_26_4_freezing_potion, match_shapeless_recipe, match_smelting_or_stonecutting};
pub mod screens;
pub use screens::{ClickType, ContextualBarMode, HudState, ScreenId, apply_slot_click, title_screen_banner};
pub mod crafting;
pub use crafting::CraftingGrid;

use mc264_core::Identifier;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiQuad {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub color_rgba: u32,
}

#[derive(Debug, Default)]
pub struct UiBatcher {
    pub quads: Vec<UiQuad>,
}

impl UiBatcher {
    pub fn push_quad(&mut self, quad: UiQuad) {
        self.quads.push(quad);
    }

    pub fn push_nine_slice(&mut self, x: f32, y: f32, w: f32, h: f32, border: f32, color_rgba: u32) {
        let iw = (w - border * 2.0).max(0.0);
        let ih = (h - border * 2.0).max(0.0);
        let xs = [(x, border), (x + border, iw), (x + border + iw, border)];
        let ys = [(y, border), (y + border, ih), (y + border + ih, border)];
        for (ry, rh) in ys {
            for (rx, rw) in xs {
                if rw > 0.0 && rh > 0.0 {
                    self.push_quad(UiQuad {
                        x: rx,
                        y: ry,
                        w: rw,
                        h: rh,
                        u0: 0.0,
                        v0: 0.0,
                        u1: 1.0,
                        v1: 1.0,
                        color_rgba,
                    });
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.quads.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemStackSlot {
    pub item: Identifier,
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct PlayerInventory {
    pub main: [Option<ItemStackSlot>; 36],
    pub armor: [Option<ItemStackSlot>; 4],
    pub offhand: Option<ItemStackSlot>,
    pub selected_hotbar: usize,
}

impl Default for PlayerInventory {
    fn default() -> Self {
        Self {
            main: std::array::from_fn(|_| None),
            armor: std::array::from_fn(|_| None),
            offhand: None,
            selected_hotbar: 0,
        }
    }
}

impl PlayerInventory {
    pub fn add_item(&mut self, item: Identifier, mut count: u8, max_stack: u8) -> u8 {
        for slot in self.main.iter_mut().flatten() {
            if slot.item == item && slot.count < max_stack {
                let space = max_stack - slot.count;
                let add = space.min(count);
                slot.count += add;
                count -= add;
                if count == 0 {
                    return 0;
                }
            }
        }
        for slot in &mut self.main {
            if slot.is_none() {
                let add = count.min(max_stack);
                *slot = Some(ItemStackSlot {
                    item: item.clone(),
                    count: add,
                });
                count -= add;
                if count == 0 {
                    return 0;
                }
            }
        }
        count
    }
}

#[derive(Debug, Clone, Default)]
pub struct JukeboxScreenMenu {
    pub disc_slots: Vec<Option<Identifier>>,
    pub active_slot: Option<usize>,
}

impl JukeboxScreenMenu {
    pub fn new(capacity: usize) -> Self {
        Self {
            disc_slots: vec![None; capacity],
            active_slot: None,
        }
    }

    pub fn insert_disc(&mut self, slot: usize, disc: Identifier) -> bool {
        if slot >= self.disc_slots.len() || self.disc_slots[slot].is_some() {
            return false;
        }
        self.disc_slots[slot] = Some(disc);
        if self.active_slot.is_none() {
            self.active_slot = Some(slot);
        }
        true
    }
}

#[derive(Debug, Clone)]
pub struct DebugFact {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct DebugGroup {
    pub title: String,
    pub facts: Vec<DebugFact>,
}

#[derive(Debug, Clone, Default)]
pub struct DebugColumn {
    pub groups: Vec<DebugGroup>,
}

impl DebugColumn {
    pub fn format_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for g in &self.groups {
            for f in &g.facts {
                out.push(format!("{}: {}", f.label, f.value));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_slice_inventory_jukebox_screen_and_f3_debug() {
        let mut batcher = UiBatcher::default();
        batcher.push_nine_slice(0.0, 0.0, 100.0, 40.0, 4.0, 0xFFFF_FFFF);
        assert_eq!(batcher.quads.len(), 9);

        let mut inv = PlayerInventory::default();
        let rem = inv.add_item(Identifier::vanilla("snow_bricks").unwrap(), 64, 64);
        assert_eq!(rem, 0);
        assert_eq!(inv.main[0].as_ref().unwrap().count, 64);

        let mut jukebox = JukeboxScreenMenu::new(9);
        assert!(jukebox.insert_disc(0, Identifier::vanilla("music_disc_flurry").unwrap()));
        assert_eq!(jukebox.active_slot, Some(0));

        let col = DebugColumn {
            groups: vec![DebugGroup {
                title: "Engine".into(),
                facts: vec![DebugFact {
                    label: "MC".into(),
                    value: "26.4 (778)".into(),
                }],
            }],
        };
        assert_eq!(col.format_lines(), vec!["MC: 26.4 (778)"]);
    }
}

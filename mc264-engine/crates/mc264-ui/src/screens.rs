use crate::{ItemStackSlot, UiBatcher, UiQuad};
use mc264_core::{MC_VERSION_ID, PROTOCOL_VERSION, WORLD_VERSION};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenId {
    TitleScreen,
    SelectWorldScreen,
    CreateWorldScreen,
    JoinMultiplayerScreen,
    PauseScreen,
    OptionsScreen,
    InGameHud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextualBarMode {
    Experience,
    JumpMeter,
    LocatorBar,
}

#[derive(Debug, Clone)]
pub struct HudState {
    pub health: f32,
    pub max_health: f32,
    pub frozen_ticks: u32,
    pub armor: u8,
    pub food: u8,
    pub air: u16,
    pub bar_mode: ContextualBarMode,
    pub subtitles: Vec<String>,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            health: 20.0,
            max_health: 20.0,
            frozen_ticks: 0,
            armor: 0,
            food: 20,
            air: 300,
            bar_mode: ContextualBarMode::Experience,
            subtitles: Vec::new(),
        }
    }
}

impl HudState {
    pub fn uses_frozen_hearts(&self) -> bool {
        self.frozen_ticks > 0
    }

    pub fn emit_hud_quads(&self, batch: &mut UiBatcher, width: f32, height: f32) {
        let hotbar_w = 182.0;
        let hotbar_x = (width - hotbar_w) * 0.5;
        let hotbar_y = height - 22.0;
        batch.push_nine_slice(hotbar_x, hotbar_y, hotbar_w, 22.0, 3.0, 0xCC222222);

        let hearts = ((self.max_health / 2.0).ceil() as usize).min(10);
        let heart_color = if self.uses_frozen_hearts() {
            0xFF55DDFF
        } else {
            0xFFFF2222
        };
        for i in 0..hearts {
            batch.push_quad(UiQuad {
                x: hotbar_x + (i as f32) * 8.0,
                y: hotbar_y - 12.0,
                w: 9.0,
                h: 9.0,
                u0: 0.0,
                v0: 0.0,
                u1: 1.0,
                v1: 1.0,
                color_rgba: heart_color,
            });
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickType {
    Pickup,
    QuickMove,
    ThrowOne,
}

pub fn apply_slot_click(
    slots: &mut [Option<ItemStackSlot>],
    carried: &mut Option<ItemStackSlot>,
    slot_idx: usize,
    click: ClickType,
) {
    if slot_idx >= slots.len() {
        return;
    }
    match click {
        ClickType::Pickup => {
            std::mem::swap(&mut slots[slot_idx], carried);
        }
        ClickType::QuickMove => {
            if let Some(item) = slots[slot_idx].take() {
                if let Some(empty) = slots.iter_mut().find(|s| s.is_none()) {
                    *empty = Some(item);
                } else {
                    slots[slot_idx] = Some(item);
                }
            }
        }
        ClickType::ThrowOne => {
            if let Some(stack) = &mut slots[slot_idx] {
                if stack.count > 1 {
                    stack.count -= 1;
                } else {
                    slots[slot_idx] = None;
                }
            }
        }
    }
}

pub fn title_screen_banner() -> String {
    format!("Minecraft {MC_VERSION_ID} (Data {WORLD_VERSION} / Proto {PROTOCOL_VERSION})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mc264_core::Identifier;

    #[test]
    fn hud_renders_frozen_hearts_and_slot_clicks_swap_and_throw() {
        let mut hud = HudState::default();
        hud.frozen_ticks = 60;
        assert!(hud.uses_frozen_hearts());
        let mut batch = UiBatcher::default();
        hud.emit_hud_quads(&mut batch, 1280.0, 720.0);
        assert!(batch.quads.len() >= 19);

        let mut slots = vec![
            Some(ItemStackSlot {
                item: Identifier::parse("minecraft:ice_ball").unwrap(),
                count: 4,
            }),
            None,
        ];
        let mut carried = None;
        apply_slot_click(&mut slots, &mut carried, 0, ClickType::ThrowOne);
        assert_eq!(slots[0].as_ref().unwrap().count, 3);
        apply_slot_click(&mut slots, &mut carried, 0, ClickType::Pickup);
        assert!(slots[0].is_none());
        assert_eq!(carried.as_ref().unwrap().count, 3);
        assert!(title_screen_banner().contains("26.4"));
    }
}

use mc264_core::Identifier;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct CraftingGrid {
    pub width: usize,
    pub height: usize,
    pub slots: Vec<Option<Identifier>>,
}

impl CraftingGrid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            slots: vec![None; width * height],
        }
    }

    pub fn set(&mut self, x: usize, y: usize, item: Option<Identifier>) {
        self.slots[y * self.width + x] = item;
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&Identifier> {
        self.slots[y * self.width + x].as_ref()
    }

    pub fn matches_shaped_json(&self, pattern: &[String], key: &serde_json::Map<String, Value>) -> bool {
        let pat_h = pattern.len();
        let pat_w = pattern.iter().map(|r| r.len()).max().unwrap_or(0);
        if pat_w > self.width || pat_h > self.height {
            return false;
        }
        for oy in 0..=(self.height - pat_h) {
            for ox in 0..=(self.width - pat_w) {
                if self.matches_at(ox, oy, pattern, key) {
                    return true;
                }
            }
        }
        false
    }

    fn matches_at(
        &self,
        ox: usize,
        oy: usize,
        pattern: &[String],
        key: &serde_json::Map<String, Value>,
    ) -> bool {
        let pat_h = pattern.len();
        let pat_w = pattern.iter().map(|r| r.len()).max().unwrap_or(0);
        for y in 0..self.height {
            for x in 0..self.width {
                let inside = x >= ox && x < ox + pat_w && y >= oy && y < oy + pat_h;
                let slot = self.get(x, y);
                if !inside {
                    if slot.is_some() {
                        return false;
                    }
                    continue;
                }
                let ch = pattern[y - oy].as_bytes().get(x - ox).copied().unwrap_or(b' ') as char;
                if ch == ' ' {
                    if slot.is_some() {
                        return false;
                    }
                } else {
                    let Some(item_id) = slot else { return false };
                    let Some(spec) = key.get(&ch.to_string()) else { return false };
                    if !ingredient_matches(spec, item_id) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn ingredient_matches(spec: &Value, item: &Identifier) -> bool {
    match spec {
        Value::String(s) => Identifier::parse(s).is_ok_and(|id| id == *item),
        Value::Array(arr) => arr.iter().any(|v| ingredient_matches(v, item)),
        Value::Object(obj) => obj
            .get("item")
            .and_then(Value::as_str)
            .and_then(|s| Identifier::parse(s).ok())
            .is_some_and(|id| id == *item),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matches_26_4_snow_bricks_2x2_shaped_recipe() {
        let mut grid = CraftingGrid::new(3, 3);
        let snow = Identifier::vanilla("snow_block").unwrap();
        grid.set(0, 0, Some(snow.clone()));
        grid.set(1, 0, Some(snow.clone()));
        grid.set(0, 1, Some(snow.clone()));
        grid.set(1, 1, Some(snow));

        let pattern = vec!["##".to_string(), "##".to_string()];
        let key = json!({ "#": "minecraft:snow_block" }).as_object().unwrap().clone();
        assert!(grid.matches_shaped_json(&pattern, &key));
    }
}

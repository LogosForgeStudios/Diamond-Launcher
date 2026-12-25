use hashbrown::HashMap;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemDisplayContext {
    None,
    ThirdPersonLeftHand,
    ThirdPersonRightHand,
    FirstPersonLeftHand,
    FirstPersonRightHand,
    Head,
    Gui,
    Ground,
    Fixed,
    OnShelf,
}

impl ItemDisplayContext {
    pub fn as_minecraft_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ThirdPersonLeftHand => "thirdperson_lefthand",
            Self::ThirdPersonRightHand => "thirdperson_righthand",
            Self::FirstPersonLeftHand => "firstperson_lefthand",
            Self::FirstPersonRightHand => "firstperson_righthand",
            Self::Head => "head",
            Self::Gui => "gui",
            Self::Ground => "ground",
            Self::Fixed => "fixed",
            Self::OnShelf => "on_shelf",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ItemRenderContext {
    pub display_context: ItemDisplayContext,
    pub bool_properties: HashMap<String, bool>,
    pub string_properties: HashMap<String, String>,
    pub float_properties: HashMap<String, f64>,
    pub bundle_selected_model: Option<String>,
}

impl Default for ItemRenderContext {
    fn default() -> Self {
        Self {
            display_context: ItemDisplayContext::Gui,
            bool_properties: HashMap::new(),
            string_properties: HashMap::new(),
            float_properties: HashMap::new(),
            bundle_selected_model: None,
        }
    }
}

impl ItemRenderContext {
    pub fn with_display(display_context: ItemDisplayContext) -> Self {
        Self {
            display_context,
            ..Self::default()
        }
    }

    pub fn set_bool(&mut self, property: impl Into<String>, value: bool) {
        self.bool_properties.insert(property.into(), value);
    }

    pub fn set_string(&mut self, property: impl Into<String>, value: impl Into<String>) {
        self.string_properties.insert(property.into(), value.into());
    }

    pub fn set_float(&mut self, property: impl Into<String>, value: f64) {
        self.float_properties.insert(property.into(), value);
    }

    fn lookup_string(&self, property: &str) -> Option<&str> {
        let stripped = property.strip_prefix("minecraft:").unwrap_or(property);
        if stripped == "display_context" {
            return Some(self.display_context.as_minecraft_str());
        }
        self.string_properties
            .get(property)
            .or_else(|| self.string_properties.get(stripped))
            .map(String::as_str)
    }

    fn lookup_bool(&self, property: &str) -> bool {
        let stripped = property.strip_prefix("minecraft:").unwrap_or(property);
        self.bool_properties
            .get(property)
            .or_else(|| self.bool_properties.get(stripped))
            .copied()
            .unwrap_or(false)
    }

    fn lookup_float(&self, property: &str) -> f64 {
        let stripped = property.strip_prefix("minecraft:").unwrap_or(property);
        self.float_properties
            .get(property)
            .or_else(|| self.float_properties.get(stripped))
            .copied()
            .unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedItemLayer {
    pub model_id: String,
    pub special_type: Option<String>,
    pub tints: Vec<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemDefinition {
    pub model: ItemModelDef,
    #[serde(default = "default_true")]
    pub hand_animation_on_swap: bool,
    #[serde(default)]
    pub oversized_in_gui: bool,
    #[serde(default = "default_swap_scale")]
    pub swap_animation_scale: f32,
}

impl ItemDefinition {
    pub fn resolve(&self, ctx: &ItemRenderContext) -> Vec<ResolvedItemLayer> {
        let mut out = Vec::new();
        self.model.resolve_into(ctx, &mut out);
        out
    }
}

fn default_true() -> bool {
    true
}

fn default_swap_scale() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum ItemModelDef {
    #[serde(rename = "minecraft:model", alias = "model")]
    Model {
        model: String,
        #[serde(default)]
        tints: Vec<Value>,
    },
    #[serde(rename = "minecraft:select", alias = "select")]
    Select {
        property: String,
        #[serde(default)]
        cases: Vec<SelectCase>,
        #[serde(default)]
        fallback: Option<Box<ItemModelDef>>,
        #[serde(flatten)]
        extra: serde_json::Map<String, Value>,
    },
    #[serde(rename = "minecraft:condition", alias = "condition")]
    Condition {
        property: String,
        on_true: Box<ItemModelDef>,
        on_false: Box<ItemModelDef>,
        #[serde(flatten)]
        extra: serde_json::Map<String, Value>,
    },
    #[serde(rename = "minecraft:composite", alias = "composite")]
    Composite {
        models: Vec<ItemModelDef>,
    },
    #[serde(rename = "minecraft:special", alias = "special")]
    Special {
        base: String,
        model: Value,
    },
    #[serde(rename = "minecraft:range_dispatch", alias = "range_dispatch")]
    RangeDispatch {
        property: String,
        #[serde(default)]
        entries: Vec<RangeEntry>,
        #[serde(default)]
        fallback: Option<Box<ItemModelDef>>,
        #[serde(flatten)]
        extra: serde_json::Map<String, Value>,
    },
    #[serde(rename = "minecraft:bundle/selected_item", alias = "bundle/selected_item")]
    BundleSelectedItem {},
    #[serde(rename = "minecraft:empty", alias = "empty")]
    Empty {},
}

impl ItemModelDef {
    pub fn resolve_into(&self, ctx: &ItemRenderContext, out: &mut Vec<ResolvedItemLayer>) {
        match self {
            Self::Model { model, tints } => {
                out.push(ResolvedItemLayer {
                    model_id: model.clone(),
                    special_type: None,
                    tints: tints.clone(),
                });
            }
            Self::Select {
                property,
                cases,
                fallback,
                ..
            } => {
                if let Some(current) = ctx.lookup_string(property) {
                    for case in cases {
                        if when_matches(&case.when, current) {
                            case.model.resolve_into(ctx, out);
                            return;
                        }
                    }
                }
                if let Some(fb) = fallback {
                    fb.resolve_into(ctx, out);
                }
            }
            Self::Condition {
                property,
                on_true,
                on_false,
                ..
            } => {
                if ctx.lookup_bool(property) {
                    on_true.resolve_into(ctx, out);
                } else {
                    on_false.resolve_into(ctx, out);
                }
            }
            Self::Composite { models } => {
                for m in models {
                    m.resolve_into(ctx, out);
                }
            }
            Self::Special { base, model } => {
                let special_type = model
                    .get("type")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                out.push(ResolvedItemLayer {
                    model_id: base.clone(),
                    special_type,
                    tints: Vec::new(),
                });
            }
            Self::RangeDispatch {
                property,
                entries,
                fallback,
                extra,
            } => {
                let scale = extra
                    .get("scale")
                    .and_then(Value::as_f64)
                    .unwrap_or(1.0);
                let val = ctx.lookup_float(property) * scale;
                let mut best: Option<&RangeEntry> = None;
                for entry in entries {
                    if val >= entry.threshold
                        && best.map_or(true, |b| entry.threshold >= b.threshold)
                    {
                        best = Some(entry);
                    }
                }
                if let Some(matched) = best {
                    matched.model.resolve_into(ctx, out);
                } else if let Some(fb) = fallback {
                    fb.resolve_into(ctx, out);
                }
            }
            Self::BundleSelectedItem {} => {
                if let Some(selected) = &ctx.bundle_selected_model {
                    out.push(ResolvedItemLayer {
                        model_id: selected.clone(),
                        special_type: None,
                        tints: Vec::new(),
                    });
                }
            }
            Self::Empty {} => {}
        }
    }
}

fn when_matches(when: &Value, current: &str) -> bool {
    match when {
        Value::String(s) => s == current,
        Value::Array(arr) => arr.iter().any(|v| v.as_str() == Some(current)),
        _ => false,
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SelectCase {
    pub when: Value,
    pub model: ItemModelDef,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RangeEntry {
    pub threshold: f64,
    pub model: ItemModelDef,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jar::Mc264Jar;
    use std::path::Path;

    #[test]
    fn resolves_all_1686_26_4_item_models_including_bow_pull_and_on_shelf() {
        let jar_path = Path::new("/tmp/mc264_research/client_26.4.jar");
        if !jar_path.exists() {
            return;
        }
        let mut jar = Mc264Jar::open(jar_path).unwrap();
        let item_paths: Vec<String> = jar
            .list_json_under("assets/minecraft/items/")
            .map(str::to_string)
            .collect();
        assert!(item_paths.len() >= 1686, "expected >=1686 items, got {}", item_paths.len());

        let gui_ctx = ItemRenderContext::with_display(ItemDisplayContext::Gui);
        let shelf_ctx = ItemRenderContext::with_display(ItemDisplayContext::OnShelf);
        for path in &item_paths {
            let def: ItemDefinition = jar.read_json(path).unwrap();
            let _ = def.resolve(&gui_ctx);
            let _ = def.resolve(&shelf_ctx);
        }

        let ice_ball: ItemDefinition = jar.read_json("assets/minecraft/items/ice_ball.json").unwrap();
        let ice_layers = ice_ball.resolve(&gui_ctx);
        assert_eq!(ice_layers.len(), 1);
        assert_eq!(ice_layers[0].model_id, "minecraft:item/ice_ball");

        let bow: ItemDefinition = jar.read_json("assets/minecraft/items/bow.json").unwrap();
        let idle = bow.resolve(&gui_ctx);
        assert_eq!(idle[0].model_id, "minecraft:item/bow");

        let mut pulling = ItemRenderContext::with_display(ItemDisplayContext::FirstPersonRightHand);
        pulling.set_bool("minecraft:using_item", true);
        pulling.set_float("minecraft:use_duration", 20.0);
        let pulled = bow.resolve(&pulling);
        assert_eq!(pulled[0].model_id, "minecraft:item/bow_pulling_2");
    }
}

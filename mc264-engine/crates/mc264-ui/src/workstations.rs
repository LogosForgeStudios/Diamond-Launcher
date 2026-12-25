use mc264_core::Identifier;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkstationResult {
    pub item_id: Identifier,
    pub count: u8,
}

pub fn match_shapeless_recipe(grid: &[Option<Identifier>], recipe_json: &Value) -> Option<WorkstationResult> {
    if recipe_json.get("type")?.as_str()? != "minecraft:crafting_shapeless" {
        return None;
    }
    let ingredients = recipe_json.get("ingredients")?.as_array()?;
    let mut provided: Vec<String> = grid
        .iter()
        .flatten()
        .map(|id| id.to_string())
        .collect();
    if provided.len() != ingredients.len() {
        return None;
    }
    for ing in ingredients {
        let wanted = ing.as_str()?;
        let pos = provided.iter().position(|p| p == wanted)?;
        provided.swap_remove(pos);
    }
    let result = recipe_json.get("result")?;
    let id = Identifier::parse(result.get("id")?.as_str()?).ok()?;
    let count = result.get("count").and_then(|c| c.as_u64()).unwrap_or(1) as u8;
    Some(WorkstationResult { item_id: id, count })
}

pub fn match_smelting_or_stonecutting(
    input: &Identifier,
    recipe_json: &Value,
) -> Option<WorkstationResult> {
    let ty = recipe_json.get("type")?.as_str()?;
    if !matches!(
        ty,
        "minecraft:smelting" | "minecraft:blasting" | "minecraft:smoking" | "minecraft:stonecutting"
    ) {
        return None;
    }
    let ing = recipe_json.get("ingredient")?;
    let matched = if let Some(s) = ing.as_str() {
        s == input.to_string()
    } else if let Some(arr) = ing.as_array() {
        arr.iter().any(|v| v.as_str() == Some(input.to_string().as_str()))
    } else {
        false
    };
    if !matched {
        return None;
    }
    let result = recipe_json.get("result")?;
    let id = Identifier::parse(result.get("id")?.as_str()?).ok()?;
    let count = result.get("count").and_then(|c| c.as_u64()).unwrap_or(1) as u8;
    Some(WorkstationResult { item_id: id, count })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrewingRecipe {
    pub base_potion: String,
    pub reagent: String,
    pub result_potion: String,
}

pub fn brew_26_4_freezing_potion(base_potion: &str, reagent: &str) -> Option<&'static str> {
    match (base_potion, reagent) {
        ("minecraft:awkward", "minecraft:ice_ball") => Some("minecraft:freezing"),
        ("minecraft:freezing", "minecraft:redstone") => Some("minecraft:long_freezing"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workstations_match_shapeless_stonecutting_and_26_4_freezing_brewing() {
        let stonecut: Value = serde_json::from_str(
            r#"{"type":"minecraft:stonecutting","ingredient":"minecraft:calcite","result":{"id":"minecraft:calcite_slab","count":2}}"#,
        )
        .unwrap();
        let res = match_smelting_or_stonecutting(
            &Identifier::parse("minecraft:calcite").unwrap(),
            &stonecut,
        )
        .unwrap();
        assert_eq!(res.item_id.to_string(), "minecraft:calcite_slab");
        assert_eq!(res.count, 2);

        let shapeless: Value = serde_json::from_str(
            r#"{"type":"minecraft:crafting_shapeless","ingredients":["minecraft:snow_block","minecraft:ice_ball"],"result":{"id":"minecraft:packed_ice_bricks","count":1}}"#,
        )
        .unwrap();
        let grid = vec![
            Some(Identifier::parse("minecraft:ice_ball").unwrap()),
            None,
            Some(Identifier::parse("minecraft:snow_block").unwrap()),
        ];
        let sres = match_shapeless_recipe(&grid, &shapeless).unwrap();
        assert_eq!(sres.item_id.to_string(), "minecraft:packed_ice_bricks");

        assert_eq!(
            brew_26_4_freezing_potion("minecraft:awkward", "minecraft:ice_ball"),
            Some("minecraft:freezing")
        );
        assert_eq!(
            brew_26_4_freezing_potion("minecraft:freezing", "minecraft:redstone"),
            Some("minecraft:long_freezing")
        );
    }
}

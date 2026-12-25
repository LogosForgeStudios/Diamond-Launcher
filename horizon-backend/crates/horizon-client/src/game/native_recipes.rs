//! Every item and recipe the game knows, made once for the mods that read
//! them (native mods' `native_recipes`, capability `recipes` of WebAssembly
//! mods, docs/mods.md), and the recipe book's known displays; placing a
//! recipe and creative gifts. The recipes are the window's own data — the
//! content root's — with the server's recipes of the types its native mods
//! had it send (`horizon:recipe_content`) in their place, while the known
//! displays follow the server's book as the recipe book does.
use super::{
    Game,
    native_hooks::{
        NativeItem as RecipeItem, NativeRecipe as Recipe, NativeRecipeKind as RecipeKind,
        NativeRecipeStack as RecipeStack, NativeRecipes as Recipes,
    },
};
use horizon_client::{
    crafting::{Ingredient, recipe_id},
    items::ItemStack,
    recipe_book::{Category, Display},
    stations::Smithing,
};
use std::{collections::HashMap, sync::Arc};

/// The tables, made once, and the recipe book's known displays with the
/// book's version they are of.
/// The most recipes a server's recipe content may carry.
const MAX_SYNCED_RECIPES: usize = 1_000_000;

#[derive(Default)]
pub(super) struct RecipeTables {
    tables: Option<Arc<Recipes>>,
    pub(super) categories: Option<HashMap<String, horizon_client::recipe_book::RecipeBookCategory>>,
    known: (Option<u64>, Arc<[i32]>),
    /// The server's recipes of the types its native mods sent (`horizon:
    /// recipe_content`) over the window's own: what `Game::recipes` reads on
    /// a client once they came.
    synced: Option<horizon_client::crafting::Recipes>,
    /// The display numbers of those recipes: the server numbers its book's
    /// displays over its own recipe set, a world's data pack recipes
    /// included, so the book numbers them the same (`Game::display_index`).
    pub(super) synced_index: Option<horizon_client::recipe_book::RecipeIndex>,
    /// The recipe content's parts so far, until its last.
    incoming: Vec<(String, serde_json::Value)>,
    /// The types that came before the player did: the mods hear of them
    /// once the helpers can answer (`recipes_received_now`).
    received: Option<Vec<String>>,
    /// The stacks mods asked the recipe viewer to show
    /// (`native_show_recipes`), heard next frame (`native_recipe_lookup`).
    pub(super) lookups: std::sync::Mutex<
        Vec<(
            horizon_client::mod_api::NativeStack,
            horizon_client::mod_api::NativeRecipeLookup,
        )>,
    >,
    /// Bumped each time a mod's recipe categories change
    /// (`native_recipe_categories_changed`).
    pub(super) categories_version: std::sync::atomic::AtomicU64,
}

/// Item id -> its index in [`Recipes::items`].
struct Index(HashMap<Arc<str>, u32>);
impl Index {
    fn stack(&self, item: &str, count: u32, components: String) -> Option<RecipeStack> {
        Some(RecipeStack {
            item: *self.0.get(item)?,
            count,
            components,
        })
    }
    fn of(&self, s: &ItemStack) -> Option<RecipeStack> {
        self.stack(&s.item, s.count, components(s))
    }
    fn any(&self, i: &Ingredient) -> Vec<RecipeStack> {
        i.order
            .iter()
            .filter_map(|id| self.stack(id, 1, String::new()))
            .collect()
    }
}

/// A stack's components beyond its item's, as vanilla's item syntax writes
/// them (`[minecraft:potion_contents={potion:"minecraft:swiftness"}]`), or "".
pub(super) fn components(s: &ItemStack) -> String {
    use horizon_world::nbt::Tag;
    let Some(Tag::Compound(entries)) = horizon_client::item_data::encode_components(s) else {
        return String::new();
    };
    let parts: Vec<String> = entries
        .iter()
        .map(|(k, v)| {
            format!(
                "{}={}",
                k.to_string_lossy(),
                horizon_client::snbt::to_snbt(v)
            )
        })
        .collect();
    format!("[{}]", parts.join(","))
}

fn recipe(id: String, kind: RecipeKind) -> Recipe {
    Recipe {
        id,
        kind,
        category: String::new(),
        group: String::new(),
        width: 0,
        height: 0,
        slots: Vec::new(),
        results: Vec::new(),
        cooking_time: 0,
        experience: 0.0,
        book_id: -1,
    }
}

impl Game<'_> {
    pub(super) fn registered_recipe_book_category(
        &mut self,
        kind: &str,
    ) -> Option<horizon_client::recipe_book::RecipeBookCategory> {
        if self.recipe_tables.categories.is_none() {
            let mut declarations = Vec::new();
            self.native_recipe_book_categories(&mut declarations);
            self.recipe_tables.categories = Some(horizon_client::recipe_book::mod_categories(
                declarations,
                self.recipes(),
                self.items(),
            ));
        }
        self.recipe_tables.categories.as_ref()?.get(kind).cloned()
    }
    /// `native_give`: `count` of `item`, refused outside a world, unless
    /// creative and for an item the game doesn't have.
    pub(super) fn recipe_give(&mut self, item: &str, count: u32) -> Result<(), String> {
        if self.player.is_none() || self.res.rest.get().is_none() {
            return Err("not in a world".into());
        }
        if !self.creative {
            return Err("only in creative mode".into());
        }
        if self.res.items().get(item).is_none() {
            return Err(format!("no item {item}"));
        }
        self.mod_give(item, count.clamp(1, 99), "");
        Ok(())
    }
    /// `native_transfer_recipe`, and with `all` as many sets as the
    /// inventory (and a mod crafting grid's sources) allow, as Shift on the
    /// recipe book places: every grid slot gets the same count, capped at the
    /// ingredients' stack size, alternatives (tags) shared out as vanilla's
    /// `StackedItemContents` does. A server from before `all` ignores it.
    /// API @API:transfer_recipe_all@.
    pub(super) fn native_transfer_recipe_all(&mut self, book_id: i32, all: bool) {
        self.transfer_viewer_recipe(book_id, all);
    }
    /// `native_place_recipe`: refused as `recipes.place` refuses it.
    pub(super) fn recipe_place(&mut self, book_id: i32, all: bool) -> Result<(), String> {
        if !self.mod_recipe_screen() {
            return Err("no screen that takes recipes is open".into());
        }
        if !self.known_displays().contains(&book_id) {
            return Err(format!(
                "recipe {book_id} is not in the player's recipe book"
            ));
        }
        self.mod_place_recipe(book_id, all);
        Ok(())
    }
    /// `recipes.give`: a creative player takes the stack as from the
    /// creative inventory; a server hears it as `SetCreativeModeSlot`
    /// through the inventory's sync, and refuses it unless creative.
    pub(super) fn mod_give(&mut self, item: &str, count: u32, components: &str) {
        let Some(max) = self.items().get(item).map(|i| i.max_stack) else {
            return;
        };
        if !self.creative {
            return;
        }
        let (damage, extra) = horizon_client::item_data::command_components(components)
            .map_or((0, None), |tag| {
                horizon_client::item_data::decode_components(Some(&tag))
            });
        let _ = self.give(ItemStack {
            item: item.into(),
            // One stack at most, as the creative inventory hands out.
            count: count.min(max),
            damage,
            extra,
        });
    }
    /// The tables, made on the first call; none while the world resources
    /// they come from are still loading behind the title on a slow start.
    pub(super) fn made_recipes(&mut self) -> Option<Arc<Recipes>> {
        self.res.rest.get()?;
        if self.recipe_tables.tables.is_none() {
            self.recipe_tables.tables = Some(Arc::new(self.make_mod_recipes()));
        }
        self.recipe_tables.tables.clone()
    }
    /// The `book_id`s the player's recipe book holds now.
    pub(super) fn known_displays(&mut self) -> Arc<[i32]> {
        if self.res.rest.get().is_none() {
            return Arc::from([]);
        }
        let (version, known) = self.recipe_book_displays();
        if self.recipe_tables.known.0 != Some(version) {
            self.recipe_tables.known = (Some(version), known.into());
        }
        self.recipe_tables.known.1.clone()
    }

    fn make_mod_recipes(&mut self) -> Recipes {
        let names = &self.pack.names;
        let items = self.items();
        let mut tags: HashMap<&str, Vec<String>> = HashMap::new();
        for (tag, members) in &items.item_tags {
            for m in members {
                tags.entry(m).or_default().push(tag.clone());
            }
        }
        let table: Vec<RecipeItem> = items
            .registry_order
            .iter()
            .map(|id| RecipeItem {
                id: id.to_string(),
                name: names.display_item(id),
                tags: tags.remove(&**id).map_or_else(Vec::new, |mut t| {
                    t.sort();
                    t
                }),
            })
            .collect();
        let index = Index(
            items
                .registry_order
                .iter()
                .enumerate()
                .map(|(i, id)| (id.clone(), i as u32))
                .collect(),
        );
        let mut out = Vec::new();
        let cooking: HashMap<String, (u32, f32)> = self
            .recipes()
            .cooking
            .iter()
            .map(|c| (recipe_id(&c.id), (c.time, c.experience)))
            .collect();
        for e in self.recipe_book_entries() {
            let furnace = |c: Category| match c.name().split('_').next() {
                Some("blast") => RecipeKind::Blasting,
                Some("smoker") => RecipeKind::Smoking,
                _ => RecipeKind::Smelting,
            };
            let kind = match &e.display {
                Display::Shaped { .. } => RecipeKind::CraftingShaped,
                Display::Shapeless(_) => RecipeKind::CraftingShapeless,
                Display::Furnace(_) => furnace(e.category),
            };
            let mut r = recipe(e.id.clone(), kind);
            r.category = e.category.name().to_owned();
            r.group = e.group.clone().unwrap_or_default();
            r.book_id = e.display_id;
            r.slots = match &e.display {
                Display::Shaped {
                    width,
                    height,
                    cells,
                } => {
                    (r.width, r.height) = (*width as u32, *height as u32);
                    cells
                        .iter()
                        .map(|c| c.as_ref().map_or_else(Vec::new, |i| index.any(i)))
                        .collect()
                }
                Display::Shapeless(list) => list.iter().map(|i| index.any(i)).collect(),
                Display::Furnace(i) => vec![index.any(i)],
            };
            // Requirements shown as other stacks (an arrow's potions): the
            // requirement's index counts the filled slots only.
            let filled: Vec<usize> = (0..r.slots.len())
                .filter(
                    |&k| !matches!(&e.display, Display::Shaped { cells, .. } if cells[k].is_none()),
                )
                .collect();
            for (req, stacks) in &e.stacks {
                if let Some(&k) = filled.get(*req) {
                    r.slots[k] = stacks.iter().filter_map(|s| index.of(s)).collect();
                }
            }
            r.results = e.results().iter().filter_map(|s| index.of(s)).collect();
            if let Some(&(time, xp)) = cooking.get(&e.id) {
                (r.cooking_time, r.experience) = (time, xp);
            }
            out.push(r);
        }
        for c in &self.recipes().cooking {
            if c.kind == "minecraft:campfire_cooking" {
                let mut r = recipe(recipe_id(&c.id), RecipeKind::Campfire);
                r.group = c.group.clone();
                r.slots = vec![index.any(&c.ingredient)];
                r.results = index.of(&c.result).into_iter().collect();
                (r.cooking_time, r.experience) = (c.time, c.experience);
                out.push(r);
            }
        }
        let stations = self.stations();
        for s in &stations.recipes.stonecutting {
            let mut r = recipe(s.id.clone(), RecipeKind::Stonecutting);
            r.slots = vec![index.any(&s.input)];
            r.results = index.of(&s.result).into_iter().collect();
            out.push(r);
        }
        for s in &stations.recipes.smithing {
            let (id, template, base, addition, results) = match s {
                Smithing::Transform {
                    id,
                    template,
                    base,
                    addition,
                    result,
                } => (
                    id,
                    template.as_ref(),
                    base,
                    addition.as_ref(),
                    result
                        .create()
                        .as_ref()
                        .and_then(|s| index.of(s))
                        .into_iter()
                        .collect(),
                ),
                Smithing::Trim {
                    id,
                    template,
                    base,
                    addition,
                    ..
                } => (id, Some(template), base, Some(addition), index.any(base)),
            };
            let mut r = recipe(id.clone(), RecipeKind::Smithing);
            r.slots = vec![
                template.map(|i| index.any(i)).unwrap_or_default(),
                index.any(base),
                addition.map(|i| index.any(i)).unwrap_or_default(),
            ];
            r.results = results;
            out.push(r);
        }
        for b in &stations.brewing.recipes {
            let potion = |p: &horizon_client::brewing::PotionIngredient| -> Vec<RecipeStack> {
                let mut item_ids: Vec<&String> = p.items.iter().collect();
                item_ids.sort();
                let mut potions: Vec<&String> = p.potions.iter().flatten().collect();
                potions.sort();
                item_ids
                    .into_iter()
                    .flat_map(|item| {
                        let one = |c: String| index.stack(item, 1, c);
                        if potions.is_empty() {
                            one(String::new()).into_iter().collect::<Vec<_>>()
                        } else {
                            potions
                                .iter()
                                .filter_map(|p| {
                                    one(format!("[minecraft:potion_contents={{potion:\"{p}\"}}]"))
                                })
                                .collect()
                        }
                    })
                    .collect()
            };
            let mut r = recipe(b.id.clone(), RecipeKind::Brewing);
            r.slots = vec![potion(&b.input), potion(&b.reagent)];
            r.results = index.of(&b.output).into_iter().collect();
            out.push(r);
        }
        append_deep_freeze_fallback_recipes(&index, &mut out);
        Recipes {
            items: table,
            recipes: out,
        }
    }
}

impl Game<'_> {
    /// The server's recipes a client was sent, over its own; None on a
    /// server and until a server sends any.
    pub(super) fn synced_recipes(&self) -> Option<&horizon_client::crafting::Recipes> {
        self.recipe_tables.synced.as_ref()
    }
    /// The display numbers the recipe book reads: the server's recipes',
    /// once a server sent them, else the world's own.
    pub(super) fn display_index(&self) -> &horizon_client::recipe_book::RecipeIndex {
        match &self.recipe_tables.synced_index {
            Some(index) => index,
            None => &self.stations().recipe_index,
        }
    }
    /// A new play session (`Login`): what the last server sent is gone.
    pub(super) fn forget_synced_recipes(&mut self) {
        self.recipe_tables.synced = None;
        self.recipe_tables.synced_index = None;
        self.recipe_tables.incoming.clear();
        self.recipe_tables.received = None;
        self.recipe_tables.tables = None;
        self.recipe_ui_forget_server_entries();
        self.forget_book();
    }
    /// `native_recipes_received` for the types that came, once the window
    /// has its player: the recipes of a join come before it, and the helpers
    /// answer nothing until then. Once a frame.
    pub(super) fn recipes_received_now(&mut self) {
        if self.player.is_some()
            && let Some(types) = self.recipe_tables.received.take()
        {
            self.native_recipes_received(&types);
        }
    }
    /// `OnDatapackSyncEvent.sendRecipes`: the recipe types the native mods
    /// want their clients to have, from this load's tables, become what the
    /// server sends its Horizon clients at a join and after `/reload`. Called
    /// once a load's tables are built, before any player hears of them.
    pub(super) fn sync_recipe_content(&mut self) {
        use horizon_client::lan::recipes;
        let mut types = Vec::new();
        self.native_datapack_sync(&mut types);
        types.sort();
        types.dedup();
        let sources = if types.is_empty() {
            Vec::new()
        } else {
            horizon_client::crafting::Recipes::sources(&self.options.resources, &self.pack_files())
                .unwrap_or_else(|e| {
                    log::warn!("Horizon: the recipes for the clients were not read: {e}");
                    Vec::new()
                })
        };
        recipes::set_content(recipes::encode_content(
            &types,
            &sources,
            recipes::sent_before(),
        ));
    }
    /// A `horizon:recipe_content` part the server sent the window. On the
    /// last, the window's tables take the server's recipes of those types in
    /// place of its own, and the mods hear of it (`RecipesReceivedEvent`).
    pub(super) fn remote_recipe_content(&mut self, data: &[u8]) {
        let part: horizon_client::lan::recipes::ContentPart = match serde_json::from_slice(data) {
            Ok(part) => part,
            Err(e) => {
                log::warn!("Horizon: bad recipe content from the server: {e}");
                return;
            }
        };
        self.recipe_tables.incoming.extend(part.recipes);
        // The server is trusted to end its parts; one that never does is
        // dropped, not kept growing.
        if self.recipe_tables.incoming.len() > MAX_SYNCED_RECIPES {
            log::warn!("Horizon: the server sent more than {MAX_SYNCED_RECIPES} recipes; dropped");
            self.recipe_tables.incoming = Vec::new();
            return;
        }
        let Some(types) = part.last else {
            return;
        };
        let received = std::mem::take(&mut self.recipe_tables.incoming);
        // No type any more: back on the window's own recipes.
        if types.is_empty() {
            self.recipe_tables.synced_index = None;
            if self.recipe_tables.synced.take().is_some() {
                self.recipe_tables.tables = None;
                self.forget_book();
                self.recipe_tables.received = Some(types);
                self.recipes_received_now();
            }
            return;
        }
        let root = &self.options.resources;
        let overlay = horizon_world::loot::PackOverlay::NONE;
        let built = horizon_client::crafting::Recipes::sources(root, &overlay).and_then(|own| {
            let of = |v: &serde_json::Value| types.iter().any(|t| v["type"].as_str() == Some(t));
            let mut all: Vec<_> = own.into_iter().filter(|(_, v)| !of(v)).collect();
            all.extend(received);
            // The server numbers the displays over these same recipes: a
            // world's data pack recipes shift the numbers of every recipe
            // after them, and the book must agree (the server's entries go
            // over its own by number).
            let index = horizon_client::recipe_book::RecipeIndex::load_from_sources(&all);
            horizon_client::crafting::Recipes::from_sources(root, self.items(), &overlay, all)
                .map(|recipes| (recipes, index))
        });
        match built {
            Ok((recipes, index)) => {
                self.recipe_tables.synced = Some(recipes);
                self.recipe_tables.synced_index = Some(index);
                // What was made of the window's own recipes is made again.
                self.recipe_tables.tables = None;
                self.forget_book();
                self.recipe_tables.received = Some(types);
                self.recipes_received_now();
            }
            Err(e) => log::warn!("Horizon: the server's recipes were not taken: {e}"),
        }
    }
}

impl Game<'_> {
    /// `native_loot_odds`: the odds of the world's loot table `table`.
    pub(super) fn loot_odds(
        &mut self,
        table: &str,
        tool: Option<&str>,
    ) -> Option<Vec<horizon_client::mod_api::NativeLootOdds>> {
        let loot = horizon_client::structure_blocks::loot_data(
            &self.options.resources,
            &self.pack_files(),
        )?;
        let odds = loot.odds(table, tool)?;
        Some(
            odds.into_iter()
                .map(|o| horizon_client::mod_api::NativeLootOdds {
                    item: o.item,
                    components: String::new(),
                    chance: o.chance,
                    min: o.min,
                    max: o.max,
                    conditions: o.conditions,
                })
                .collect(),
        )
    }
}

impl Game<'_> {
    /// The recipe lookups mods asked for since the last frame
    /// (`native_show_recipes`), heard by the recipe viewers.
    pub(super) fn recipe_lookups_now(&mut self) {
        let lookups = std::mem::take(
            &mut *self
                .recipe_tables
                .lookups
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        for (stack, lookup) in lookups {
            let mut handled = false;
            self.native_recipe_lookup(&stack, &lookup, &mut handled);
        }
    }
}


/// Pattern layout for a built-in Minecraft 26.4 ("Deep Freeze") fallback recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeepFreezePattern {
    Square2x2,
    Slab3x1,
    Stairs3x3,
    Wall3x2,
    Column1x2,
    Stonecutting,
}

/// Declarative recipe specification for 26.4 Deep Freeze block families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DeepFreezeRecipeSpec {
    id: &'static str,
    pattern: DeepFreezePattern,
    input: &'static str,
    result: &'static str,
    count: u32,
}

const DEEP_FREEZE_FALLBACK_RECIPES: &[DeepFreezeRecipeSpec] = &[
    // Snow bricks family
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_bricks",
        pattern: DeepFreezePattern::Square2x2,
        input: "minecraft:snow_block",
        result: "minecraft:snow_bricks",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_bricks_from_snow_block_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_block",
        result: "minecraft:snow_bricks",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_slab",
        pattern: DeepFreezePattern::Slab3x1,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_slab",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_slab_from_snow_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_slab_from_snow_block_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_block",
        result: "minecraft:snow_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_stairs",
        pattern: DeepFreezePattern::Stairs3x3,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_stairs",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_stairs_from_snow_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_stairs_from_snow_block_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_block",
        result: "minecraft:snow_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_wall",
        pattern: DeepFreezePattern::Wall3x2,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_wall",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_wall_from_snow_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_bricks",
        result: "minecraft:snow_brick_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:snow_brick_wall_from_snow_block_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:snow_block",
        result: "minecraft:snow_brick_wall",
        count: 1,
    },
    // Packed ice bricks & chiseled packed ice family
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_bricks",
        pattern: DeepFreezePattern::Square2x2,
        input: "minecraft:packed_ice",
        result: "minecraft:packed_ice_bricks",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_bricks_from_packed_ice_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice",
        result: "minecraft:packed_ice_bricks",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_slab",
        pattern: DeepFreezePattern::Slab3x1,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_slab",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_slab_from_packed_ice_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_slab_from_packed_ice_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice",
        result: "minecraft:packed_ice_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_stairs",
        pattern: DeepFreezePattern::Stairs3x3,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_stairs",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_stairs_from_packed_ice_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_stairs_from_packed_ice_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice",
        result: "minecraft:packed_ice_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_wall",
        pattern: DeepFreezePattern::Wall3x2,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_wall",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_wall_from_packed_ice_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:packed_ice_brick_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:packed_ice_brick_wall_from_packed_ice_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice",
        result: "minecraft:packed_ice_brick_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:chiseled_packed_ice",
        pattern: DeepFreezePattern::Column1x2,
        input: "minecraft:packed_ice_brick_slab",
        result: "minecraft:chiseled_packed_ice",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:chiseled_packed_ice_from_packed_ice_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice",
        result: "minecraft:chiseled_packed_ice",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:chiseled_packed_ice_from_packed_ice_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:packed_ice_bricks",
        result: "minecraft:chiseled_packed_ice",
        count: 1,
    },
    // Calcite slab/stairs/wall
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_slab",
        pattern: DeepFreezePattern::Slab3x1,
        input: "minecraft:calcite",
        result: "minecraft:calcite_slab",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_slab_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:calcite_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_stairs",
        pattern: DeepFreezePattern::Stairs3x3,
        input: "minecraft:calcite",
        result: "minecraft:calcite_stairs",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_stairs_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:calcite_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_wall",
        pattern: DeepFreezePattern::Wall3x2,
        input: "minecraft:calcite",
        result: "minecraft:calcite_wall",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_wall_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:calcite_wall",
        count: 1,
    },
    // Polished calcite family
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite",
        pattern: DeepFreezePattern::Square2x2,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_slab",
        pattern: DeepFreezePattern::Slab3x1,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_slab",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_slab_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_slab_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_stairs",
        pattern: DeepFreezePattern::Stairs3x3,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_stairs",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_stairs_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_stairs_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_wall",
        pattern: DeepFreezePattern::Wall3x2,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_wall",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_wall_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_wall_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_wall",
        count: 1,
    },
    // Polished calcite bricks family
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_bricks",
        pattern: DeepFreezePattern::Square2x2,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_bricks",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_bricks_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_bricks",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_bricks_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_bricks",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_slab",
        pattern: DeepFreezePattern::Slab3x1,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_slab",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_slab_from_polished_calcite_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_slab_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_slab_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_brick_slab",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_stairs",
        pattern: DeepFreezePattern::Stairs3x3,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_stairs",
        count: 4,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_stairs_from_polished_calcite_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_stairs_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_stairs_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_brick_stairs",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_wall",
        pattern: DeepFreezePattern::Wall3x2,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_wall",
        count: 6,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_wall_from_polished_calcite_bricks_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite_bricks",
        result: "minecraft:polished_calcite_brick_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_wall_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:polished_calcite_brick_wall",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:polished_calcite_brick_wall_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:polished_calcite_brick_wall",
        count: 1,
    },
    // Calcite pillar
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_pillar",
        pattern: DeepFreezePattern::Column1x2,
        input: "minecraft:polished_calcite",
        result: "minecraft:calcite_pillar",
        count: 2,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_pillar_from_polished_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:polished_calcite",
        result: "minecraft:calcite_pillar",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:calcite_pillar_from_calcite_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:calcite",
        result: "minecraft:calcite_pillar",
        count: 1,
    },
    // Chiseled soulshale
    DeepFreezeRecipeSpec {
        id: "minecraft:chiseled_soulshale",
        pattern: DeepFreezePattern::Column1x2,
        input: "minecraft:soulshale_slab",
        result: "minecraft:chiseled_soulshale",
        count: 1,
    },
    DeepFreezeRecipeSpec {
        id: "minecraft:chiseled_soulshale_from_soulshale_stonecutting",
        pattern: DeepFreezePattern::Stonecutting,
        input: "minecraft:soulshale",
        result: "minecraft:chiseled_soulshale",
        count: 1,
    },
];

/// Append built-in 26.4 ("Deep Freeze") fallback recipes for any block-family
/// recipe not already provided by loaded data packs or synced server tables.
fn append_deep_freeze_fallback_recipes(index: &Index, out: &mut Vec<Recipe>) {
    let existing: std::collections::HashSet<String> = out.iter().map(|r| r.id.clone()).collect();
    for spec in DEEP_FREEZE_FALLBACK_RECIPES {
        if existing.contains(spec.id) {
            continue;
        }
        let Some(input) = index.stack(spec.input, 1, String::new()) else {
            continue;
        };
        let Some(result) = index.stack(spec.result, spec.count, String::new()) else {
            continue;
        };
        let kind = match spec.pattern {
            DeepFreezePattern::Stonecutting => RecipeKind::Stonecutting,
            _ => RecipeKind::CraftingShaped,
        };
        let mut r = recipe(spec.id.to_owned(), kind);
        if kind == RecipeKind::CraftingShaped {
            r.category = "crafting_building_blocks".to_owned();
        }
        let one = || vec![input.clone()];
        let empty = Vec::new;
        match spec.pattern {
            DeepFreezePattern::Square2x2 => {
                (r.width, r.height) = (2, 2);
                r.slots = vec![one(), one(), one(), one()];
            }
            DeepFreezePattern::Slab3x1 => {
                (r.width, r.height) = (3, 1);
                r.slots = vec![one(), one(), one()];
            }
            DeepFreezePattern::Stairs3x3 => {
                (r.width, r.height) = (3, 3);
                r.slots = vec![
                    one(),
                    empty(),
                    empty(),
                    one(),
                    one(),
                    empty(),
                    one(),
                    one(),
                    one(),
                ];
            }
            DeepFreezePattern::Wall3x2 => {
                (r.width, r.height) = (3, 2);
                r.slots = vec![one(), one(), one(), one(), one(), one()];
            }
            DeepFreezePattern::Column1x2 => {
                (r.width, r.height) = (1, 2);
                r.slots = vec![one(), one()];
            }
            DeepFreezePattern::Stonecutting => {
                r.slots = vec![one()];
            }
        }
        r.results = vec![result];
        out.push(r);
    }
}

#[cfg(test)]
mod deep_freeze_recipe_tests {
    use super::*;
    use std::collections::HashSet;

    fn full_deep_freeze_index() -> Index {
        let items = [
            "minecraft:snow_block",
            "minecraft:snow_bricks",
            "minecraft:snow_brick_slab",
            "minecraft:snow_brick_stairs",
            "minecraft:snow_brick_wall",
            "minecraft:packed_ice",
            "minecraft:packed_ice_bricks",
            "minecraft:packed_ice_brick_slab",
            "minecraft:packed_ice_brick_stairs",
            "minecraft:packed_ice_brick_wall",
            "minecraft:chiseled_packed_ice",
            "minecraft:calcite",
            "minecraft:calcite_slab",
            "minecraft:calcite_stairs",
            "minecraft:calcite_wall",
            "minecraft:polished_calcite",
            "minecraft:polished_calcite_slab",
            "minecraft:polished_calcite_stairs",
            "minecraft:polished_calcite_wall",
            "minecraft:polished_calcite_bricks",
            "minecraft:polished_calcite_brick_slab",
            "minecraft:polished_calcite_brick_stairs",
            "minecraft:polished_calcite_brick_wall",
            "minecraft:calcite_pillar",
            "minecraft:soulshale",
            "minecraft:soulshale_slab",
            "minecraft:chiseled_soulshale",
        ];
        Index(
            items
                .into_iter()
                .enumerate()
                .map(|(i, id)| (Arc::<str>::from(id), i as u32))
                .collect(),
        )
    }

    #[test]
    fn deep_freeze_fallback_recipe_ids_are_unique_and_complete() {
        let ids: HashSet<&str> = DEEP_FREEZE_FALLBACK_RECIPES.iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), DEEP_FREEZE_FALLBACK_RECIPES.len());

        let index = full_deep_freeze_index();
        let mut out = Vec::new();
        append_deep_freeze_fallback_recipes(&index, &mut out);
        assert_eq!(out.len(), DEEP_FREEZE_FALLBACK_RECIPES.len());

        let by_id: HashMap<&str, &Recipe> = out.iter().map(|r| (r.id.as_str(), r)).collect();
        for required in [
            "minecraft:snow_bricks",
            "minecraft:snow_brick_slab",
            "minecraft:snow_brick_stairs",
            "minecraft:snow_brick_wall",
            "minecraft:packed_ice_bricks",
            "minecraft:packed_ice_brick_slab",
            "minecraft:packed_ice_brick_stairs",
            "minecraft:packed_ice_brick_wall",
            "minecraft:chiseled_packed_ice",
            "minecraft:calcite_slab",
            "minecraft:calcite_stairs",
            "minecraft:calcite_wall",
            "minecraft:polished_calcite",
            "minecraft:polished_calcite_slab",
            "minecraft:polished_calcite_stairs",
            "minecraft:polished_calcite_wall",
            "minecraft:polished_calcite_bricks",
            "minecraft:polished_calcite_brick_slab",
            "minecraft:polished_calcite_brick_stairs",
            "minecraft:polished_calcite_brick_wall",
            "minecraft:calcite_pillar",
            "minecraft:chiseled_soulshale",
        ] {
            let r = by_id
                .get(required)
                .unwrap_or_else(|| panic!("missing shaped fallback recipe {required}"));
            assert_eq!(r.kind, RecipeKind::CraftingShaped);
            assert_eq!(r.category, "crafting_building_blocks");
            assert_eq!(r.results.len(), 1);
        }

        // Verify stairs 3x3 pattern (6 filled cells, 3 empty cells) and pillar 1x2 -> 2.
        let stairs = by_id["minecraft:snow_brick_stairs"];
        assert_eq!((stairs.width, stairs.height), (3, 3));
        assert_eq!(stairs.slots.iter().filter(|s| !s.is_empty()).count(), 6);
        assert_eq!(stairs.results[0].count, 4);

        let pillar = by_id["minecraft:calcite_pillar"];
        assert_eq!((pillar.width, pillar.height), (1, 2));
        assert_eq!(pillar.results[0].count, 2);

        let cut = by_id["minecraft:chiseled_soulshale_from_soulshale_stonecutting"];
        assert_eq!(cut.kind, RecipeKind::Stonecutting);
        assert_eq!(cut.slots.len(), 1);
        assert_eq!(cut.results[0].count, 1);
    }

    #[test]
    fn deep_freeze_fallback_skips_existing_and_unregistered_items() {
        let index = full_deep_freeze_index();
        let mut out = vec![recipe(
            "minecraft:snow_bricks".to_owned(),
            RecipeKind::CraftingShaped,
        )];
        append_deep_freeze_fallback_recipes(&index, &mut out);
        assert_eq!(
            out.iter().filter(|r| r.id == "minecraft:snow_bricks").count(),
            1
        );

        let partial = Index(HashMap::from([
            (Arc::<str>::from("minecraft:snow_block"), 0),
            (Arc::<str>::from("minecraft:snow_bricks"), 1),
        ]));
        let mut partial_out = Vec::new();
        append_deep_freeze_fallback_recipes(&partial, &mut partial_out);
        assert_eq!(partial_out.len(), 2);
        assert!(partial_out.iter().any(|r| r.id == "minecraft:snow_bricks"));
        assert!(partial_out
            .iter()
            .any(|r| r.id == "minecraft:snow_bricks_from_snow_block_stonecutting"));
    }
}

#[cfg(test)]
#[path = "recipe_viewer_tests.rs"]
mod recipe_viewer_tests;

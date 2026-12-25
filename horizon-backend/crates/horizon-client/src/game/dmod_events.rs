use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BusKind {
    ModBus,
    #[default]
    GameBus,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum EventPriority {
    Highest = 200,
    High = 100,
    #[default]
    Normal = 0,
    Low = -100,
    Lowest = -200,
}

impl EventPriority {
    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

impl From<EventPriority> for i32 {
    fn from(value: EventPriority) -> Self {
        value as i32
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TriState {
    #[default]
    Default = 0,
    Allow = 1,
    Deny = 2,
}

impl TriState {
    pub const fn is_default(self) -> bool {
        matches!(self, Self::Default)
    }

    pub const fn is_allow(self) -> bool {
        matches!(self, Self::Allow)
    }

    pub const fn is_deny(self) -> bool {
        matches!(self, Self::Deny)
    }

    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    pub const fn from_i32(value: i32) -> Self {
        match value {
            1 => Self::Allow,
            2 | -1 => Self::Deny,
            _ => Self::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HookContract {
    #[default]
    Listen,
    Cancel,
    Replace,
    Collect,
}

pub struct EventId;

impl EventId {
    pub const CHAT_RECEIVE: i32 = 1;
    pub const CHAT_SEND: i32 = 2;
    pub const ATTACK_BLOCK: i32 = 3;
    pub const USE_ITEM: i32 = 4;
    pub const BLOCK_BREAK: i32 = 5;
    pub const INTERACT_ENTITY: i32 = 6;
    pub const BLOCK_PLACE: i32 = 7;
    pub const ENTITY_DAMAGE: i32 = 8;
    pub const ENTITY_DEATH: i32 = 9;
    pub const PLAYER_RESPAWN: i32 = 10;
    pub const DIMENSION_CHANGE: i32 = 11;
    pub const CHUNK_LOAD: i32 = 12;
    pub const CHUNK_UNLOAD: i32 = 13;
    pub const ITEM_PICKUP: i32 = 14;
    pub const ITEM_CRAFTED: i32 = 15;
    pub const SERVER_START: i32 = 16;
    pub const SERVER_STOP: i32 = 17;
    pub const COMPUTE_FOV: i32 = 18;
    pub const NEIGHBOR_NOTIFY: i32 = 19;
    pub const ADVANCEMENT_GRANT: i32 = 20;
    pub const MOD_INIT: i32 = 21;
    pub const CLIENT_TICK: i32 = 22;
    pub const SERVER_TICK: i32 = 23;
    pub const WORLD_LOAD: i32 = 24;
    pub const WORLD_UNLOAD: i32 = 25;
    pub const KEY_PRESS: i32 = 26;
    pub const MOUSE_CLICK: i32 = 27;
    pub const RENDER_HUD: i32 = 28;
    pub const RENDER_WORLD: i32 = 29;
    pub const PLAYER_JOIN: i32 = 30;
    pub const PLAYER_LEAVE: i32 = 31;
    pub const PACKET_RECEIVE: i32 = 32;
    pub const PACKET_SEND: i32 = 33;
    pub const ENTITY_SPAWN: i32 = 34;
    pub const COMMAND_REGISTER: i32 = 35;
    pub const RESOURCE_RELOAD: i32 = 36;
    pub const SCREEN_OPEN: i32 = 37;
    pub const SCREEN_CLOSE: i32 = 38;
    pub const TOOLTIP_GATHER: i32 = 39;
    pub const LOOT_TABLE_LOAD: i32 = 40;

    pub const fn name(event_id: i32) -> &'static str {
        match event_id {
            Self::CHAT_RECEIVE => "CHAT_RECEIVE",
            Self::CHAT_SEND => "CHAT_SEND",
            Self::ATTACK_BLOCK => "ATTACK_BLOCK",
            Self::USE_ITEM => "USE_ITEM",
            Self::BLOCK_BREAK => "BLOCK_BREAK",
            Self::INTERACT_ENTITY => "INTERACT_ENTITY",
            Self::BLOCK_PLACE => "BLOCK_PLACE",
            Self::ENTITY_DAMAGE => "ENTITY_DAMAGE",
            Self::ENTITY_DEATH => "ENTITY_DEATH",
            Self::PLAYER_RESPAWN => "PLAYER_RESPAWN",
            Self::DIMENSION_CHANGE => "DIMENSION_CHANGE",
            Self::CHUNK_LOAD => "CHUNK_LOAD",
            Self::CHUNK_UNLOAD => "CHUNK_UNLOAD",
            Self::ITEM_PICKUP => "ITEM_PICKUP",
            Self::ITEM_CRAFTED => "ITEM_CRAFTED",
            Self::SERVER_START => "SERVER_START",
            Self::SERVER_STOP => "SERVER_STOP",
            Self::COMPUTE_FOV => "COMPUTE_FOV",
            Self::NEIGHBOR_NOTIFY => "NEIGHBOR_NOTIFY",
            Self::ADVANCEMENT_GRANT => "ADVANCEMENT_GRANT",
            Self::MOD_INIT => "MOD_INIT",
            Self::CLIENT_TICK => "CLIENT_TICK",
            Self::SERVER_TICK => "SERVER_TICK",
            Self::WORLD_LOAD => "WORLD_LOAD",
            Self::WORLD_UNLOAD => "WORLD_UNLOAD",
            Self::KEY_PRESS => "KEY_PRESS",
            Self::MOUSE_CLICK => "MOUSE_CLICK",
            Self::RENDER_HUD => "RENDER_HUD",
            Self::RENDER_WORLD => "RENDER_WORLD",
            Self::PLAYER_JOIN => "PLAYER_JOIN",
            Self::PLAYER_LEAVE => "PLAYER_LEAVE",
            Self::PACKET_RECEIVE => "PACKET_RECEIVE",
            Self::PACKET_SEND => "PACKET_SEND",
            Self::ENTITY_SPAWN => "ENTITY_SPAWN",
            Self::COMMAND_REGISTER => "COMMAND_REGISTER",
            Self::RESOURCE_RELOAD => "RESOURCE_RELOAD",
            Self::SCREEN_OPEN => "SCREEN_OPEN",
            Self::SCREEN_CLOSE => "SCREEN_CLOSE",
            Self::TOOLTIP_GATHER => "TOOLTIP_GATHER",
            Self::LOOT_TABLE_LOAD => "LOOT_TABLE_LOAD",
            _ => "UNKNOWN",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSubscription {
    pub mod_idx: usize,
    pub mod_id: String,
    pub bus: BusKind,
    pub priority: i32,
    pub receive_cancelled: bool,
    pub phase: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HookContext {
    pub event_id: i32,
    pub contract: HookContract,
    pub cancelled: bool,
    pub tri_state: TriState,
    pub f32_params: [f32; 8],
    pub i32_params: [i32; 8],
    pub str_params: Vec<String>,
    pub collected_strings: Vec<String>,
    pub claimed_by: Option<String>,
    pub conflicts: Vec<(String, String, i32)>,
}

impl HookContext {
    pub fn new(event_id: i32, contract: HookContract) -> Self {
        Self {
            event_id,
            contract,
            cancelled: false,
            tri_state: TriState::Default,
            f32_params: [0.0; 8],
            i32_params: [0; 8],
            str_params: Vec::new(),
            collected_strings: Vec::new(),
            claimed_by: None,
            conflicts: Vec::new(),
        }
    }

    pub fn reset(&mut self, event_id: i32, contract: HookContract) {
        self.event_id = event_id;
        self.contract = contract;
        self.cancelled = false;
        self.tri_state = TriState::Default;
        self.f32_params = [0.0; 8];
        self.i32_params = [0; 8];
        self.str_params.clear();
        self.collected_strings.clear();
        self.claimed_by = None;
        self.conflicts.clear();
    }

    pub fn try_claim(&mut self, mod_id: &str) -> bool {
        match &self.claimed_by {
            None => {
                self.claimed_by = Some(mod_id.to_string());
                true
            }
            Some(owner) if owner == mod_id => true,
            Some(owner) => {
                self.conflicts
                    .push((owner.clone(), mod_id.to_string(), self.event_id));
                false
            }
        }
    }

    pub fn should_dispatch(&self, receive_cancelled: bool) -> bool {
        !self.cancelled || receive_cancelled
    }

    pub fn push_collected(&mut self, value: impl Into<String>) {
        self.collected_strings.push(value.into());
    }

    pub fn has_conflicts(&self) -> bool {
        !self.conflicts.is_empty()
    }
}

#[derive(Debug, Clone)]
struct SubscriptionEntry {
    event_id: Option<i32>,
    sub: EventSubscription,
}

#[derive(Debug, Clone, Default)]
pub struct EventBus {
    subscriptions: Vec<SubscriptionEntry>,
    phase_edges: Vec<(String, String)>,
    cached_phase_ranks: HashMap<String, usize>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&mut self, sub: EventSubscription) {
        self.subscriptions.push(SubscriptionEntry {
            event_id: None,
            sub,
        });
        self.cached_phase_ranks = self.compute_phase_ranks();
    }

    pub fn subscribe_event(&mut self, event_id: i32, sub: EventSubscription) {
        self.subscriptions.push(SubscriptionEntry {
            event_id: Some(event_id),
            sub,
        });
        self.cached_phase_ranks = self.compute_phase_ranks();
    }

    pub fn clear(&mut self) {
        self.subscriptions.clear();
        self.phase_edges.clear();
        self.cached_phase_ranks.clear();
    }

    pub fn add_phase_order(&mut self, before: &str, after: &str) {
        if before == after {
            return;
        }
        let edge = (before.to_string(), after.to_string());
        if !self.phase_edges.contains(&edge) {
            self.phase_edges.push(edge);
            self.cached_phase_ranks = self.compute_phase_ranks();
        }
    }

    fn compute_phase_ranks(&self) -> HashMap<String, usize> {
        let mut nodes: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        for (before, after) in &self.phase_edges {
            if seen.insert(before.clone()) {
                nodes.push(before.clone());
            }
            if seen.insert(after.clone()) {
                nodes.push(after.clone());
            }
        }

        for entry in &self.subscriptions {
            if seen.insert(entry.sub.phase.clone()) {
                nodes.push(entry.sub.phase.clone());
            }
        }

        let mut indegree: HashMap<String, usize> =
            nodes.iter().map(|n| (n.clone(), 0)).collect();
        let mut adj: HashMap<String, Vec<String>> =
            nodes.iter().map(|n| (n.clone(), Vec::new())).collect();

        for (before, after) in &self.phase_edges {
            if let Some(list) = adj.get_mut(before) {
                if !list.contains(after) {
                    list.push(after.clone());
                    if let Some(deg) = indegree.get_mut(after) {
                        *deg += 1;
                    }
                }
            }
        }

        let mut queue: VecDeque<String> = VecDeque::new();
        for node in &nodes {
            if indegree.get(node).copied().unwrap_or(0) == 0 {
                queue.push_back(node.clone());
            }
        }

        let mut ranks: HashMap<String, usize> = HashMap::new();
        let mut next_rank = 0usize;

        while let Some(node) = queue.pop_front() {
            ranks.insert(node.clone(), next_rank);
            next_rank += 1;
            if let Some(neighbors) = adj.get(&node) {
                for next in neighbors {
                    if let Some(deg) = indegree.get_mut(next) {
                        *deg = deg.saturating_sub(1);
                        if *deg == 0 {
                            queue.push_back(next.clone());
                        }
                    }
                }
            }
        }

        for node in nodes {
            if !ranks.contains_key(&node) {
                ranks.insert(node, next_rank);
                next_rank += 1;
            }
        }

        ranks
    }

    pub fn ordered_subscribers(
        &self,
        event_id: i32,
        active_mods: &[(usize, String)],
    ) -> Vec<(usize, bool)> {
        if self.subscriptions.is_empty() || active_mods.is_empty() {
            return Vec::new();
        }
        let phase_ranks = &self.cached_phase_ranks;
        let mut matched: Vec<(usize, i32, usize, bool)> = Vec::new();

        for entry in &self.subscriptions {
            if let Some(target_id) = entry.event_id {
                if target_id != event_id {
                    continue;
                }
            }

            let is_active = active_mods.iter().any(|(idx, id)| {
                *idx == entry.sub.mod_idx
                    && (entry.sub.mod_id.is_empty() || id == &entry.sub.mod_id)
            });
            if !is_active {
                continue;
            }

            let phase_rank = phase_ranks
                .get(&entry.sub.phase)
                .copied()
                .unwrap_or(usize::MAX);
            matched.push((
                phase_rank,
                entry.sub.priority,
                entry.sub.mod_idx,
                entry.sub.receive_cancelled,
            ));
        }

        matched.sort_by_key(|&(phase_rank, priority, mod_idx, _)| {
            (phase_rank, Reverse(priority), mod_idx)
        });

        matched
            .into_iter()
            .map(|(_, _, mod_idx, receive_cancelled)| (mod_idx, receive_cancelled))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sub(
        mod_idx: usize,
        mod_id: &str,
        priority: i32,
        receive_cancelled: bool,
        phase: &str,
    ) -> EventSubscription {
        EventSubscription {
            mod_idx,
            mod_id: mod_id.to_string(),
            bus: BusKind::GameBus,
            priority,
            receive_cancelled,
            phase: phase.to_string(),
        }
    }

    #[test]
    fn test_priority_ordering_and_mod_idx_tiebreak() {
        let mut bus = EventBus::new();
        let active = vec![
            (0, "mod_a".to_string()),
            (1, "mod_b".to_string()),
            (2, "mod_c".to_string()),
            (3, "mod_d".to_string()),
            (4, "mod_e".to_string()),
        ];

        bus.subscribe(make_sub(3, "mod_d", EventPriority::Low.as_i32(), false, "default"));
        bus.subscribe(make_sub(2, "mod_c", EventPriority::Normal.as_i32(), false, "default"));
        bus.subscribe(make_sub(1, "mod_b", EventPriority::Normal.as_i32(), false, "default"));
        bus.subscribe(make_sub(0, "mod_a", EventPriority::Highest.as_i32(), false, "default"));
        bus.subscribe(make_sub(4, "mod_e", EventPriority::Lowest.as_i32(), false, "default"));

        let ordered = bus.ordered_subscribers(EventId::CHAT_RECEIVE, &active);
        assert_eq!(
            ordered,
            vec![
                (0, false),
                (1, false),
                (2, false),
                (3, false),
                (4, false),
            ]
        );
    }

    #[test]
    fn test_phase_ordering_overrides_priority() {
        let mut bus = EventBus::new();
        bus.add_phase_order("early", "default");
        bus.add_phase_order("default", "late");

        let active = vec![
            (0, "late_high".to_string()),
            (1, "early_low".to_string()),
            (2, "default_normal".to_string()),
        ];

        bus.subscribe(make_sub(0, "late_high", EventPriority::Highest.as_i32(), false, "late"));
        bus.subscribe(make_sub(1, "early_low", EventPriority::Lowest.as_i32(), false, "early"));
        bus.subscribe(make_sub(2, "default_normal", EventPriority::Normal.as_i32(), false, "default"));

        let ordered = bus.ordered_subscribers(EventId::BLOCK_BREAK, &active);
        assert_eq!(ordered, vec![(1, false), (2, false), (0, false)]);
    }

    #[test]
    fn test_receive_cancelled_filtering() {
        let mut bus = EventBus::new();
        let active = vec![
            (0, "canceller".to_string()),
            (1, "skip_on_cancel".to_string()),
            (2, "always_listen".to_string()),
        ];

        bus.subscribe(make_sub(0, "canceller", EventPriority::High.as_i32(), false, "default"));
        bus.subscribe(make_sub(1, "skip_on_cancel", EventPriority::Normal.as_i32(), false, "default"));
        bus.subscribe(make_sub(2, "always_listen", EventPriority::Low.as_i32(), true, "default"));

        let ordered = bus.ordered_subscribers(EventId::CHAT_SEND, &active);
        let mut ctx = HookContext::new(EventId::CHAT_SEND, HookContract::Cancel);
        let mut executed = Vec::new();

        for (mod_idx, receive_cancelled) in ordered {
            if !ctx.should_dispatch(receive_cancelled) {
                continue;
            }
            executed.push(mod_idx);
            if mod_idx == 0 {
                ctx.cancelled = true;
            }
        }

        assert_eq!(executed, vec![0, 2]);
        assert!(ctx.cancelled);
    }

    #[test]
    fn test_tristate_variants() {
        let mut ctx = HookContext::new(EventId::ATTACK_BLOCK, HookContract::Cancel);
        assert_eq!(ctx.tri_state, TriState::Default);
        assert!(ctx.tri_state.is_default());

        ctx.tri_state = TriState::Allow;
        assert!(ctx.tri_state.is_allow());
        assert_eq!(ctx.tri_state as u8, 1);

        ctx.tri_state = TriState::Deny;
        assert!(ctx.tri_state.is_deny());
        assert_eq!(ctx.tri_state as u8, 2);
    }

    #[test]
    fn test_hook_context_replace_chaining() {
        let mut bus = EventBus::new();
        let active = vec![
            (0, "fov_base".to_string()),
            (1, "fov_zoom".to_string()),
        ];

        bus.subscribe_event(
            EventId::COMPUTE_FOV,
            make_sub(0, "fov_base", EventPriority::High.as_i32(), false, "default"),
        );
        bus.subscribe_event(
            EventId::COMPUTE_FOV,
            make_sub(1, "fov_zoom", EventPriority::Normal.as_i32(), false, "default"),
        );

        let mut ctx = HookContext::new(EventId::COMPUTE_FOV, HookContract::Replace);
        ctx.f32_params[0] = 70.0;
        ctx.i32_params[0] = 1;
        ctx.str_params.push("base".to_string());

        for (mod_idx, receive_cancelled) in bus.ordered_subscribers(EventId::COMPUTE_FOV, &active) {
            if ctx.should_dispatch(receive_cancelled) {
                if mod_idx == 0 {
                    ctx.f32_params[0] += 10.0;
                    ctx.str_params[0] = "boosted".to_string();
                } else if mod_idx == 1 {
                    ctx.f32_params[0] *= 0.5;
                    ctx.i32_params[0] = 2;
                }
            }
        }

        assert!((ctx.f32_params[0] - 40.0).abs() < f32::EPSILON);
        assert_eq!(ctx.i32_params[0], 2);
        assert_eq!(ctx.str_params, vec!["boosted".to_string()]);
    }

    #[test]
    fn test_hook_context_collect_chaining() {
        let mut bus = EventBus::new();
        let active = vec![
            (0, "tooltip_a".to_string()),
            (1, "tooltip_b".to_string()),
        ];

        bus.subscribe_event(
            EventId::TOOLTIP_GATHER,
            make_sub(0, "tooltip_a", EventPriority::High.as_i32(), false, "default"),
        );
        bus.subscribe_event(
            EventId::TOOLTIP_GATHER,
            make_sub(1, "tooltip_b", EventPriority::Low.as_i32(), false, "default"),
        );

        let mut ctx = HookContext::new(EventId::TOOLTIP_GATHER, HookContract::Collect);
        for (mod_idx, receive_cancelled) in
            bus.ordered_subscribers(EventId::TOOLTIP_GATHER, &active)
        {
            if ctx.should_dispatch(receive_cancelled) {
                ctx.push_collected(format!("line_from_{mod_idx}"));
            }
        }

        assert_eq!(
            ctx.collected_strings,
            vec!["line_from_0".to_string(), "line_from_1".to_string()]
        );
    }

    #[test]
    fn test_exclusive_try_claim_conflict_logging() {
        let mut ctx = HookContext::new(EventId::USE_ITEM, HookContract::Replace);

        assert!(ctx.try_claim("mod_alpha"));
        assert!(ctx.try_claim("mod_alpha"));
        assert!(!ctx.has_conflicts());

        assert!(!ctx.try_claim("mod_beta"));
        assert!(ctx.has_conflicts());
        assert_eq!(ctx.claimed_by.as_deref(), Some("mod_alpha"));
        assert_eq!(
            ctx.conflicts,
            vec![("mod_alpha".to_string(), "mod_beta".to_string(), EventId::USE_ITEM)]
        );

        ctx.reset(EventId::SERVER_START, HookContract::Listen);
        assert_eq!(ctx.event_id, EventId::SERVER_START);
        assert_eq!(ctx.contract, HookContract::Listen);
        assert!(ctx.claimed_by.is_none());
        assert!(!ctx.has_conflicts());
    }

    #[test]
    fn test_active_mod_filtering_and_clear() {
        let mut bus = EventBus::new();
        bus.subscribe(make_sub(0, "mod_a", 0, false, "default"));
        bus.subscribe(make_sub(1, "mod_b", 0, false, "default"));

        let active = vec![(1, "mod_b".to_string())];
        assert_eq!(bus.ordered_subscribers(EventId::CLIENT_TICK, &active), vec![(1, false)]);

        bus.clear();
        assert!(bus.ordered_subscribers(EventId::CLIENT_TICK, &active).is_empty());
    }
}

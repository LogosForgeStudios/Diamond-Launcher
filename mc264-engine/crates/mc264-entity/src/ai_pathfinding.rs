use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

pub const GOAL_FLAG_MOVE: u8 = 1 << 0;
pub const GOAL_FLAG_LOOK: u8 = 1 << 1;
pub const GOAL_FLAG_JUMP: u8 = 1 << 2;
pub const GOAL_FLAG_TARGET: u8 = 1 << 3;

#[derive(Debug, Clone)]
pub struct GoalSlot {
    pub name: &'static str,
    pub priority: u8,
    pub flags: u8,
    pub active: bool,
}

#[derive(Debug, Default)]
pub struct GoalSelector {
    goals: Vec<GoalSlot>,
}

impl GoalSelector {
    pub fn add_goal(&mut self, name: &'static str, priority: u8, flags: u8) {
        self.goals.push(GoalSlot {
            name,
            priority,
            flags,
            active: false,
        });
        self.goals.sort_by_key(|g| g.priority);
    }

    pub fn tick<F: Fn(&str) -> bool>(&mut self, can_use: F) -> Vec<&'static str> {
        let mut locked_flags: u8 = 0;
        let mut running = Vec::new();
        for g in &mut self.goals {
            if can_use(g.name) && (locked_flags & g.flags) == 0 {
                g.active = true;
                locked_flags |= g.flags;
                running.push(g.name);
            } else {
                g.active = false;
            }
        }
        running
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathType {
    Open,
    Walkable,
    Blocked,
    Water,
    Lava,
    DangerFire,
    PowderSnow,
    BrittleIce,
}

impl PathType {
    pub fn malus(self) -> Option<u32> {
        match self {
            Self::Walkable => Some(1),
            Self::Open => Some(2),
            Self::Water => Some(8),
            Self::BrittleIce => Some(6),
            Self::PowderSnow => Some(12),
            Self::DangerFire => Some(16),
            Self::Blocked | Self::Lava => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct OpenNode {
    f_cost: u32,
    g_cost: u32,
    pos: [i32; 3],
}

impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost.cmp(&self.f_cost).then_with(|| other.g_cost.cmp(&self.g_cost))
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn find_path_astar<F>(
    start: [i32; 3],
    goal: [i32; 3],
    max_nodes: usize,
    classify: F,
) -> Option<Vec<[i32; 3]>>
where
    F: Fn([i32; 3]) -> PathType,
{
    let heuristic = |a: [i32; 3], b: [i32; 3]| -> u32 {
        ((a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()) as u32
    };

    let mut open = BinaryHeap::new();
    let mut g_scores: HashMap<[i32; 3], u32> = HashMap::new();
    let mut came_from: HashMap<[i32; 3], [i32; 3]> = HashMap::new();

    g_scores.insert(start, 0);
    open.push(OpenNode {
        f_cost: heuristic(start, goal),
        g_cost: 0,
        pos: start,
    });

    let dirs = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 0, 1],
        [0, 0, -1],
        [1, 1, 0],
        [-1, 1, 0],
        [0, 1, 1],
        [0, 1, -1],
        [1, -1, 0],
        [-1, -1, 0],
        [0, -1, 1],
        [0, -1, -1],
    ];

    let mut expanded = 0usize;
    while let Some(curr) = open.pop() {
        if curr.pos == goal {
            let mut path = vec![goal];
            let mut p = goal;
            while let Some(&prev) = came_from.get(&p) {
                path.push(prev);
                p = prev;
            }
            path.reverse();
            return Some(path);
        }
        expanded += 1;
        if expanded >= max_nodes {
            return None;
        }
        for d in dirs {
            let next = [curr.pos[0] + d[0], curr.pos[1] + d[1], curr.pos[2] + d[2]];
            let Some(step_cost) = classify(next).malus() else {
                continue;
            };
            let tentative_g = curr.g_cost.saturating_add(step_cost);
            if tentative_g < *g_scores.get(&next).unwrap_or(&u32::MAX) {
                came_from.insert(next, curr.pos);
                g_scores.insert(next, tentative_g);
                open.push(OpenNode {
                    f_cost: tentative_g + heuristic(next, goal),
                    g_cost: tentative_g,
                    pos: next,
                });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goal_selector_enforces_priority_mutex_flags() {
        let mut sel = GoalSelector::default();
        sel.add_goal("wander", 5, GOAL_FLAG_MOVE);
        sel.add_goal("melee_attack", 1, GOAL_FLAG_MOVE | GOAL_FLAG_LOOK);
        sel.add_goal("target_player", 1, GOAL_FLAG_TARGET);

        let active = sel.tick(|_| true);
        assert!(active.contains(&"melee_attack"));
        assert!(active.contains(&"target_player"));
        assert!(!active.contains(&"wander"));
    }

    #[test]
    fn astar_pathfinder_routes_around_lava_barrier() {
        let path = find_path_astar([0, 64, 0], [4, 64, 0], 512, |p| {
            if p[1] != 64 {
                PathType::Blocked
            } else if p[0] == 2 && p[2] == 0 {
                PathType::Lava
            } else {
                PathType::Walkable
            }
        })
        .expect("should find path around lava");
        assert_eq!(path.first().copied(), Some([0, 64, 0]));
        assert_eq!(path.last().copied(), Some([4, 64, 0]));
        assert!(!path.contains(&[2, 64, 0]));
    }
}

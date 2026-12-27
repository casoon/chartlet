//! Where the nodes and bands of a Sankey diagram stand.

// Node counts are at most 40, far below what an `f64` holds exactly.
#![allow(clippy::cast_precision_loss)]

use crate::spec::SankeyGraph;

/// The points along the top edge of a band, and back along the bottom edge.
const SAMPLES: usize = 16;
/// The room between two nodes of a column at most.
const GAP: f64 = 10.0;
/// The room between two loops of flows back.
const LOOP_GAP: f64 = 6.0;
/// The share of the width between the columns that the loops beside an outer column take at most.
const LOOP_SHARE: f64 = 0.25;
/// The sweeps that move nodes towards the average place of their neighbours.
const SWEEPS: usize = 6;

pub(super) struct Plan<'a> {
    graph: &'a SankeyGraph,
    pub node_width: f64,
    pub columns: usize,
    pub spacing: f64,
    pub rank: Vec<usize>,
    /// The palette color, from 1, of every node.
    pub color: Vec<usize>,
    x: Vec<f64>,
    y: Vec<f64>,
    height: Vec<f64>,
    /// Where each link leaves its source and enters its target: the top edge.
    slots: Vec<(f64, f64)>,
    scale: f64,
    /// The loops of the flows back, below the nodes: for each link, its outline.
    loops: Vec<Option<Vec<(f64, f64)>>>,
    /// The height the loops of the flows back take below the nodes.
    pub loop_room: f64,
    /// The largest scale that keeps the loops beside the outer columns within their room.
    most_scale: f64,
}

impl<'a> Plan<'a> {
    /// The places of everything in a box `(x, y, width, height)`, with the room `beside` it, left
    /// and right, that holds labels and that loops may run through.
    pub(super) fn new(
        graph: &'a SankeyGraph,
        bounds: (f64, f64, f64, f64),
        beside: (f64, f64),
        node_width: f64,
    ) -> Self {
        let rank = graph
            .ranks
            .clone()
            .expect("validated Sankey diagrams have no cycle");
        let columns = rank.iter().max().map_or(1, |most| most + 1);
        let mut order = initial_order(&rank, columns);
        if !graph.listed {
            for sweep in 0..SWEEPS {
                sweep_columns(graph, &mut order, sweep % 2 == 0);
            }
            uncross(graph, &rank, &mut order);
        }
        let mut plan = Self {
            graph,
            node_width,
            columns,
            spacing: 0.0,
            color: colors(graph, &order),
            x: vec![0.0; rank.len()],
            y: vec![0.0; rank.len()],
            height: vec![0.0; rank.len()],
            slots: vec![(0.0, 0.0); graph.links.len()],
            scale: 0.0,
            loops: vec![None; graph.links.len()],
            loop_room: 0.0,
            most_scale: f64::MAX,
            rank,
        };
        // The loops may run under the labels beside the outer columns, and take what they need
        // beyond that from the bands, as long as the columns stay apart.
        let spare = (bounds.2 - 2.0 * node_width * columns as f64).max(0.0) * LOOP_SHARE;
        plan.most_scale = plan.scale_for_loops((beside.0 + spare, beside.1 + spare));
        plan.place_nodes(&order, bounds.1, bounds.3);
        // The flows back run below the nodes: make room for them, then place the nodes again.
        let room = plan.room_for_loops();
        if room > 0.0 {
            plan.place_nodes(&order, bounds.1, bounds.3 - room);
            plan.loop_room = room;
        }
        let (left, right) = plan.reach_of_loops();
        let (left, right) = ((left - beside.0).max(0.0), (right - beside.1).max(0.0));
        if columns > 1 {
            plan.spacing = (bounds.2 - left - right - node_width) / (columns - 1) as f64;
        }
        plan.x = plan
            .rank
            .iter()
            .map(|r| bounds.0 + left + plan.spacing * *r as f64)
            .collect();
        plan.place_slots();
        plan.place_loops();
        plan
    }

    /// The flows back that leave the last column or enter the first, with how many leave or enter
    /// the same node before them; `last` tells which column.
    fn outer_loops(&self, last: bool) -> impl Iterator<Item = (f64, usize)> {
        let mut seen = vec![0; self.graph.labels.len()];
        let mut found = Vec::new();
        for (&(from, to, value), back) in self.graph.links.iter().zip(&self.graph.back) {
            let node = if last { from } else { to };
            if *back && self.graph.is_edge(node, last) {
                found.push((value, seen[node]));
                seen[node] += 1;
            }
        }
        found.into_iter()
    }

    /// The largest scale at which no loop reaches further than `room` beside the first and the
    /// last column.
    fn scale_for_loops(&self, room: (f64, f64)) -> f64 {
        let scale = |last: bool, room: f64| {
            self.outer_loops(last)
                .map(|(value, before)| (room - loop_reach(before, 0.0)).max(4.0) / value)
                .fold(f64::MAX, f64::min)
        };
        scale(false, room.0).min(scale(true, room.1))
    }

    /// How far the loops reach left of the first column and right of the last.
    fn reach_of_loops(&self) -> (f64, f64) {
        let reach = |last: bool| {
            self.outer_loops(last)
                .map(|(value, before)| loop_reach(before, value * self.scale))
                .fold(0.0, f64::max)
        };
        (reach(false), reach(true))
    }

    /// How much room the loops of the flows back need below the nodes, at the scale the nodes
    /// were first placed by.
    fn room_for_loops(&self) -> f64 {
        let thicknesses: Vec<f64> = (0..self.graph.links.len())
            .filter(|link| self.graph.back[*link])
            .map(|link| self.graph.links[link].2 * self.scale)
            .collect();
        if thicknesses.is_empty() {
            0.0
        } else {
            16.0 + thicknesses.iter().map(|t| t + LOOP_GAP).sum::<f64>()
        }
    }

    /// The outline of every flow back: out of its source to the right, down below the nodes,
    /// back to the left under them, up and into its target from the left.
    fn place_loops(&mut self) {
        let bottom = (0..self.graph.labels.len())
            .map(|node| self.y[node] + self.height[node])
            .fold(0.0, f64::max);
        let mut below = bottom + 12.0;
        let mut leaving: Vec<usize> = vec![0; self.graph.labels.len()];
        let mut entering: Vec<usize> = vec![0; self.graph.labels.len()];
        for link in 0..self.graph.links.len() {
            if !self.graph.back[link] {
                continue;
            }
            let (from, to, value) = self.graph.links[link];
            let thickness = value * self.scale;
            let (start, end) = self.slots[link];
            let reach_out = self.x[from] + self.node_width;
            let reach_in = self.x[to];
            let outer_right = reach_out + loop_reach(leaving[from], thickness);
            let outer_left = reach_in - loop_reach(entering[to], thickness);
            leaving[from] += 1;
            entering[to] += 1;
            let floor = below + thickness;
            below = floor + LOOP_GAP;
            self.loops[link] = Some(vec![
                (reach_out, start),
                (outer_right, start),
                (outer_right, floor),
                (outer_left, floor),
                (outer_left, end),
                (reach_in, end),
                (reach_in, end + thickness),
                (outer_left + thickness, end + thickness),
                (outer_left + thickness, floor - thickness),
                (outer_right - thickness, floor - thickness),
                (outer_right - thickness, start + thickness),
                (reach_out, start + thickness),
            ]);
        }
    }

    fn place_nodes(&mut self, order: &[Vec<usize>], top: f64, available: f64) {
        let most = order.iter().map(Vec::len).max().unwrap_or(1);
        let gap = if most > 1 {
            GAP.min(available * 0.25 / (most - 1) as f64)
        } else {
            GAP
        };
        self.scale = order
            .iter()
            .map(|column| {
                let sum: f64 = column.iter().map(|node| self.graph.size(*node)).sum();
                (available - gap * (column.len() - 1) as f64) / sum
            })
            .fold(self.most_scale, f64::min);
        for column in order {
            let used: f64 = column
                .iter()
                .map(|node| (self.graph.size(*node) * self.scale).max(2.0))
                .sum::<f64>()
                + gap * (column.len() - 1) as f64;
            let mut at = top + (available - used) / 2.0;
            for node in column {
                self.height[*node] = (self.graph.size(*node) * self.scale).max(2.0);
                self.y[*node] = at;
                at += self.height[*node] + gap;
            }
        }
    }

    /// Stacks the links along the nodes they leave and enter, by the place of the other end.
    fn place_slots(&mut self) {
        for node in 0..self.graph.labels.len() {
            for outgoing in [true, false] {
                let mut mine: Vec<usize> = (0..self.graph.links.len())
                    .filter(|link| {
                        let (from, to, _) = self.graph.links[*link];
                        if outgoing { from == node } else { to == node }
                    })
                    .collect();
                let other = |link: &usize| {
                    let (from, to, _) = self.graph.links[*link];
                    let end = if outgoing { to } else { from };
                    self.y[end] + self.height[end] / 2.0
                };
                // The flows back take the places at the bottom of the node.
                crate::sort::by(&mut mine, |a, b| {
                    self.graph.back[*a]
                        .cmp(&self.graph.back[*b])
                        .then_with(|| other(a).total_cmp(&other(b)))
                });
                let mut at = self.y[node];
                for link in mine {
                    let slot = &mut self.slots[link];
                    if outgoing {
                        slot.0 = at;
                    } else {
                        slot.1 = at;
                    }
                    at += self.graph.links[link].2 * self.scale;
                }
            }
        }
    }

    /// A node as `(x, y, height)`.
    pub(super) fn node(&self, node: usize) -> (f64, f64, f64) {
        (self.x[node], self.y[node], self.height[node])
    }

    /// The outline of a link: along the top edge from its source to its target, back along the
    /// bottom edge, the edges easing from one level to the other.
    pub(super) fn band(&self, link: usize) -> Vec<(f64, f64)> {
        if let Some(outline) = &self.loops[link] {
            return outline.clone();
        }
        let (from, to, value) = self.graph.links[link];
        let (start, end) = self.slots[link];
        let thickness = value * self.scale;
        let x0 = self.x[from] + self.node_width;
        let x1 = self.x[to];
        let at = |step: usize| {
            let t = step as f64 / SAMPLES as f64;
            let ease = t * t * (3.0 - 2.0 * t);
            (x0 + (x1 - x0) * t, start + (end - start) * ease)
        };
        (0..=SAMPLES)
            .map(at)
            .chain((0..=SAMPLES).rev().map(|step| {
                let (x, y) = at(step);
                (x, y + thickness)
            }))
            .collect()
    }
}

impl SankeyGraph {
    /// Whether a node stands in the last column (`last`) or the first.
    pub(crate) fn is_edge(&self, node: usize, last: bool) -> bool {
        let ranks = self.ranks.as_ref().expect("validated");
        let most = ranks.iter().max().copied().unwrap_or(0);
        if last {
            ranks[node] == most
        } else {
            ranks[node] == 0
        }
    }
}

fn initial_order(rank: &[usize], columns: usize) -> Vec<Vec<usize>> {
    let mut order = vec![Vec::new(); columns];
    for (node, column) in rank.iter().enumerate() {
        order[*column].push(node);
    }
    order
}

/// Orders each column by the weighted average place of its neighbours in the column before it
/// (`forward`) or after it.
fn sweep_columns(graph: &SankeyGraph, order: &mut [Vec<usize>], forward: bool) {
    let columns: Vec<usize> = if forward {
        (1..order.len()).collect()
    } else {
        (0..order.len().saturating_sub(1)).rev().collect()
    };
    for column in columns {
        let places: Vec<f64> = {
            let mut places = vec![0.0; graph.labels.len()];
            for members in order.iter() {
                for (position, node) in members.iter().enumerate() {
                    places[*node] = (position as f64 + 0.5) / members.len() as f64;
                }
            }
            places
        };
        let key = |node: usize| {
            let (sum, weight) = graph
                .links
                .iter()
                .zip(&graph.back)
                .filter(|(_, back)| !**back)
                .map(|(link, _)| link)
                .fold((0.0, 0.0), |(sum, weight), &(from, to, value)| {
                    let other = if forward {
                        (to == node).then_some(from)
                    } else {
                        (from == node).then_some(to)
                    };
                    other.map_or((sum, weight), |other| {
                        (sum + places[other] * value, weight + value)
                    })
                });
            if weight > 0.0 {
                sum / weight
            } else {
                places[node]
            }
        };
        let keys: Vec<(usize, f64)> = order[column]
            .iter()
            .map(|node| (*node, key(*node)))
            .collect();
        let mut keyed = keys;
        crate::sort::by(&mut keyed, |a, b| a.1.total_cmp(&b.1));
        order[column] = keyed.into_iter().map(|(node, _)| node).collect();
    }
}

/// A node that names its color has it; every other node takes the next palette color, column by
/// column from the top, so that neighbours differ. A band takes the color of the node it leaves.
fn colors(graph: &SankeyGraph, order: &[Vec<usize>]) -> Vec<usize> {
    let mut color = vec![0; graph.labels.len()];
    let mut turn = 0;
    for node in order.iter().flatten() {
        color[*node] = graph.colors[*node].unwrap_or_else(|| {
            turn += 1;
            (turn - 1) % 4 + 1
        });
    }
    color
}

/// How many pairs of links cross: two links that share columns and change sides between the
/// first and the last of them. A link that skips a column is placed on the straight line between
/// its ends there.
fn crossings(graph: &SankeyGraph, rank: &[usize], order: &[Vec<usize>]) -> usize {
    let mut place = vec![0.0; rank.len()];
    for column in order {
        for (position, node) in column.iter().enumerate() {
            place[*node] = (position as f64 + 0.5) / column.len() as f64;
        }
    }
    let at = |link: &(usize, usize, f64), column: usize| {
        let (from, to) = (rank[link.0], rank[link.1]);
        let t = (column - from) as f64 / (to - from) as f64;
        place[link.0] + (place[link.1] - place[link.0]) * t
    };
    let mut count = 0;
    let forward: Vec<&(usize, usize, f64)> = graph
        .links
        .iter()
        .zip(&graph.back)
        .filter(|(_, back)| !**back)
        .map(|(link, _)| link)
        .collect();
    for (index, first) in forward.iter().enumerate() {
        for second in &forward[index + 1..] {
            let start = rank[first.0].max(rank[second.0]);
            let end = rank[first.1].min(rank[second.1]);
            if start > end {
                continue;
            }
            let (before, after) = (
                at(first, start) - at(second, start),
                at(first, end) - at(second, end),
            );
            if before * after < -1e-12 {
                count += 1;
            }
        }
    }
    count
}

/// Swaps neighbours in a column while that lets fewer links cross.
fn uncross(graph: &SankeyGraph, rank: &[usize], order: &mut [Vec<usize>]) {
    let mut best = crossings(graph, rank, order);
    loop {
        let mut improved = false;
        for column in 0..order.len() {
            for position in 1..order[column].len() {
                order[column].swap(position - 1, position);
                let now = crossings(graph, rank, order);
                if now < best {
                    best = now;
                    improved = true;
                } else {
                    order[column].swap(position - 1, position);
                }
            }
        }
        if !improved {
            break;
        }
    }
}

fn count_f(count: usize) -> f64 {
    count as f64
}

/// How far a loop of `thickness` reaches beside its node, past the `before` loops there.
fn loop_reach(before: usize, thickness: f64) -> f64 {
    8.0 + 8.0 * count_f(before) + thickness
}

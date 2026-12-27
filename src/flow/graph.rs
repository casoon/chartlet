//! The layered layout of a flow chart, in the steps of the classic method: break cycles, assign
//! layers, insert placeholders where an edge spans several layers, order every layer to keep
//! crossings few, and place the items of each layer across the flow.
//!
//! Every step is deterministic: ties fall back to the order of the specification.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{Diagram, Shape};

/// An item of a layer: a step, or a placeholder that carries an edge through the layer.
pub(super) struct Item {
    pub node: Option<usize>,
    pub lane: Option<usize>,
    /// The groups the item lies in, outermost first; for a placeholder those both ends of its edge
    /// lie in.
    pub groups: Vec<usize>,
}

impl Item {
    /// How many frames lie between this item and `other`: those around one but not the other.
    pub(super) fn frames_between(&self, other: &Self) -> usize {
        let common = self
            .groups
            .iter()
            .zip(&other.groups)
            .take_while(|(a, b)| a == b)
            .count();
        self.groups.len() + other.groups.len() - 2 * common
    }
}

/// The items an edge passes, from where the layout lets it start to where it ends. `reversed`
/// marks an edge the layout turned around to break a cycle; it is drawn back the other way.
pub(super) struct Chain {
    pub items: Vec<usize>,
    pub reversed: bool,
}

/// How an item sorts within its layer: lane, the means of the groups it lies in level by level
/// ending with its own barycenter, and its earlier position.
type SortKey = (usize, Vec<(f64, usize)>, usize);

pub(super) struct Graph {
    pub items: Vec<Item>,
    /// The items of each layer, in their order across the flow.
    pub layers: Vec<Vec<usize>>,
    /// The layer of each item.
    pub layer: Vec<usize>,
    /// The position of each item within its layer.
    pub position: Vec<usize>,
    /// The chain of every edge; `None` for an edge from a step to itself.
    pub chains: Vec<Option<Chain>>,
    /// Per item, its neighbours in the layer before and the layer after, with a weight: how much
    /// it matters that the link between them runs straight.
    pub before: Vec<Vec<(usize, f64)>>,
    pub after: Vec<Vec<(usize, f64)>>,
}

impl Graph {
    pub(super) fn new(diagram: &Diagram) -> Self {
        let nodes = diagram.nodes.len();
        let ends = &diagram.ends();
        let (reversed, directed, node_layers) = layered(diagram, ends);
        let mut items: Vec<Item> = (0..nodes)
            .map(|node| Item {
                node: Some(node),
                lane: diagram.nodes[node].lane,
                groups: diagram.chain(diagram.nodes[node].group),
            })
            .collect();
        let mut layer = node_layers.clone();
        let mut chains = Vec::with_capacity(ends.len());
        for (index, edge) in directed.iter().enumerate() {
            let Some((from, to)) = *edge else {
                chains.push(None);
                continue;
            };
            let mut chain = vec![from];
            // The frames both ends lie in; the way between them stays inside.
            let shared: Vec<usize> = items[from]
                .groups
                .iter()
                .zip(&items[to].groups)
                .take_while(|(a, b)| a == b)
                .map(|(a, _)| *a)
                .collect();
            let (first, last) = (node_layers[from], node_layers[to]);
            for between in first + 1..last {
                // A placeholder keeps to the lane of the step it comes from for the first half of
                // the way, then to the lane of the step it goes to. The way back keeps to the
                // lane of the step it returns to, so that it does not cross the lanes in between
                // twice.
                let lane = if reversed[index] {
                    items[to].lane
                } else if (between - first) * 2 <= last - first {
                    items[from].lane
                } else {
                    items[to].lane
                };
                chain.push(items.len());
                items.push(Item {
                    node: None,
                    lane,
                    groups: shared.clone(),
                });
                layer.push(between);
            }
            chain.push(to);
            chains.push(Some(Chain {
                items: chain,
                reversed: reversed[index],
            }));
        }
        let count = node_layers.iter().copied().max().map_or(0, |last| last + 1);
        let mut layers = vec![Vec::new(); count];
        for (item, &at) in layer.iter().enumerate() {
            layers[at].push(item);
        }
        let mut before = vec![Vec::new(); items.len()];
        let mut after = vec![Vec::new(); items.len()];
        for (index, chain) in chains.iter().enumerate() {
            let Some(chain) = chain else { continue };
            let main = diagram.edges[index].main;
            // A stem holds the ball of an interface at its component.
            let stem = diagram.nodes[diagram.edges[index].from].shape == Shape::Interface;
            for pair in chain.items.windows(2) {
                let placeholders = pair
                    .iter()
                    .filter(|item| items[**item].node.is_none())
                    .count();
                // Long edges and the main path should run straight, other links may bend.
                let weight = match (main, placeholders) {
                    _ if stem => 12.0,
                    (true, _) => 6.0,
                    (false, 2) => 8.0,
                    (false, 1) => 2.0,
                    (false, _) => 1.0,
                };
                after[pair[0]].push((pair[1], weight));
                before[pair[1]].push((pair[0], weight));
            }
        }
        let mut graph = Self {
            position: vec![0; items.len()],
            items,
            layers,
            layer,
            chains,
            before,
            after,
        };
        graph.order();
        graph
    }

    fn renumber(&mut self) {
        for layer in &self.layers {
            for (position, item) in layer.iter().enumerate() {
                self.position[*item] = position;
            }
        }
    }

    /// Orders every layer by the mean position of each item's neighbours, sweeping down and up
    /// the layers, and keeps the order with the fewest crossings. Within a layer, items keep to
    /// their lanes and the members of a group stay together: the order of the specification starts
    /// out sorted by lane, and an order that splits a group is never kept.
    fn order(&mut self) {
        let items = &self.items;
        for layer in &mut self.layers {
            crate::sort::by_key(layer, |item| items[*item].lane.unwrap_or(0));
        }
        self.renumber();
        let mut best = self
            .groups_together()
            .then(|| (self.crossings(), self.layers.clone()));
        for sweep in 0..16 {
            let down = sweep % 2 == 0;
            let order: Vec<usize> = if down {
                (1..self.layers.len()).collect()
            } else {
                (0..self.layers.len().saturating_sub(1)).rev().collect()
            };
            for layer in order {
                self.sort_layer(layer, down);
            }
            let crossings = self.crossings();
            if best.as_ref().is_none_or(|best| crossings < best.0) && self.groups_together() {
                best = Some((crossings, self.layers.clone()));
            }
        }
        if let Some((_, layers)) = best {
            self.layers = layers;
        }
        self.renumber();
    }

    /// Whether the members of every group stand next to each other in every layer.
    fn groups_together(&self) -> bool {
        self.layers.iter().all(|layer| {
            let mut closed: Vec<usize> = Vec::new();
            let mut open: &[usize] = &[];
            for item in layer {
                let groups = &self.items[*item].groups;
                if groups.iter().any(|group| closed.contains(group)) {
                    return false;
                }
                closed.extend(open.iter().filter(|group| !groups.contains(group)));
                open = groups;
            }
            true
        })
    }

    fn sort_layer(&mut self, layer: usize, down: bool) {
        let barycenter = |item: usize| {
            let neighbours = if down {
                &self.before[item]
            } else {
                &self.after[item]
            };
            if neighbours.is_empty() {
                return crate::layout::count(self.position[item]);
            }
            let total: f64 = neighbours.iter().map(|(_, weight)| weight).sum();
            neighbours
                .iter()
                .map(|(other, weight)| crate::layout::count(self.position[*other]) * weight)
                .sum::<f64>()
                / total
        };
        let items = &self.layers[layer];
        let own: Vec<f64> = items.iter().map(|item| barycenter(*item)).collect();
        // The members of a group share the mean of their barycenters, level by level, so that a
        // group stays together and so do the groups inside it.
        let keys: Vec<SortKey> = items
            .iter()
            .zip(&own)
            .map(|(item, key)| {
                let mut path: Vec<(f64, usize)> = self.items[*item]
                    .groups
                    .iter()
                    .map(|group| {
                        let members: Vec<f64> = items
                            .iter()
                            .zip(&own)
                            .filter(|(other, _)| self.items[**other].groups.contains(group))
                            .map(|(_, key)| *key)
                            .collect();
                        let mean =
                            members.iter().sum::<f64>() / crate::layout::count(members.len());
                        (mean, *group)
                    })
                    .collect();
                path.push((*key, usize::MAX));
                (
                    self.items[*item].lane.unwrap_or(0),
                    path,
                    self.position[*item],
                )
            })
            .collect();
        let mut order: Vec<usize> = (0..items.len()).collect();
        crate::sort::by(&mut order, |a, b| {
            let (a, b) = (&keys[*a], &keys[*b]);
            let path =
                a.1.iter()
                    .zip(&b.1)
                    .map(|(a, b)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                    .find(|order| order.is_ne())
                    .unwrap_or(std::cmp::Ordering::Equal);
            a.0.cmp(&b.0).then(path).then(a.2.cmp(&b.2))
        });
        let sorted: Vec<usize> = order.iter().map(|index| items[*index]).collect();
        self.layers[layer] = sorted;
        for (position, item) in self.layers[layer].iter().enumerate() {
            self.position[*item] = position;
        }
    }

    /// The crossings between the links of every pair of adjacent layers.
    fn crossings(&self) -> usize {
        let mut total = 0;
        for layer in &self.layers {
            let links: Vec<(usize, usize)> = layer
                .iter()
                .flat_map(|item| {
                    self.after[*item]
                        .iter()
                        .map(|(next, _)| (self.position[*item], self.position[*next]))
                })
                .collect();
            for (index, a) in links.iter().enumerate() {
                total += links[index + 1..]
                    .iter()
                    .filter(|b| (a.0 < b.0 && a.1 > b.1) || (a.0 > b.0 && a.1 < b.1))
                    .count();
            }
        }
        total
    }
}

/// Breaks the cycles of the diagram and assigns every step its layer. Returns which edges were
/// turned around, every edge as it runs in the layout (`None` for an edge from a step to
/// itself), and the layer of every step. Steps that share a rank are layered as one: cycles are
/// broken and layers assigned between ranks, and every step takes the layer of its rank.
#[allow(clippy::type_complexity)]
fn layered(
    diagram: &Diagram,
    ends: &[(usize, usize)],
) -> (Vec<bool>, Vec<Option<(usize, usize)>>, Vec<usize>) {
    let (rank, ranks) = ranks_of(diagram.nodes.len(), &diagram.ranks);
    let rank_ends: Vec<(usize, usize)> = ends
        .iter()
        .map(|&(from, to)| (rank[from], rank[to]))
        .collect();
    let main: Vec<bool> = diagram.edges.iter().map(|edge| edge.main).collect();
    let reversed = feedback_edges(ranks, &rank_ends, &main);
    let directed: Vec<Option<(usize, usize)>> = ends
        .iter()
        .zip(&reversed)
        .map(|(&(from, to), &reversed)| match (from == to, reversed) {
            (true, _) => None,
            (false, false) => Some((from, to)),
            (false, true) => Some((to, from)),
        })
        .collect();
    let rank_edges: Vec<Option<(usize, usize)>> = directed
        .iter()
        .map(|edge| edge.map(|(from, to)| (rank[from], rank[to])))
        .collect();
    // The ball of an interface lies right before its component, where its stem runs into it.
    let mut late = vec![false; ranks];
    for (node, spec) in diagram.nodes.iter().enumerate() {
        if spec.shape == Shape::Interface {
            late[rank[node]] = true;
        }
    }
    let rank_layers = layers(ranks, &rank_edges, &late);
    let mut layer: Vec<usize> = rank.iter().map(|rank| rank_layers[*rank]).collect();
    pull_out_of_frames(diagram, &directed, &mut layer);
    keep_balls_with_components(diagram, &directed, &mut layer);
    place_frame_notes(diagram, ends, &mut layer);
    (reversed, directed, layer)
}

/// Moves the ball of an interface whose component lies after a frame it does not belong to, but
/// which still spans the ball's layer, out of that frame's layers: kept out of the frame, it would
/// stand far beside it, away from its component. The component moves along where it ends the
/// flow; one that leads on keeps its layer, and so does the ball when that leaves no room.
fn keep_balls_with_components(
    diagram: &Diagram,
    edges: &[Option<(usize, usize)>],
    layer: &mut [usize],
) {
    let leads_on = |node: usize| edges.iter().flatten().any(|(from, _)| *from == node);
    for &(ball, component) in edges.iter().flatten() {
        if diagram.nodes[ball].shape != Shape::Interface {
            continue;
        }
        for group in 0..diagram.groups.len() {
            if diagram.inside(ball, group) {
                continue;
            }
            let span = (0..layer.len())
                .filter(|&node| diagram.inside(node, group))
                .map(|node| layer[node]);
            let (Some(first), Some(last)) = (span.clone().min(), span.max()) else {
                continue;
            };
            if layer[ball] < first || layer[ball] > last || layer[component] <= last {
                continue;
            }
            if layer[component] > last + 1 {
                layer[ball] = last + 1;
            } else if !leads_on(component) {
                layer[ball] = last + 1;
                layer[component] = last + 2;
            }
        }
    }
}

/// Moves a note on a frame, a note node in a group without a line, to the first layer of the
/// steps of its group, so that it stands at the frame's head; in a group of nothing else it stays
/// in the first layer.
fn place_frame_notes(diagram: &Diagram, ends: &[(usize, usize)], layer: &mut [usize]) {
    let frame_note = |node: usize| {
        diagram.nodes[node].shape == Shape::Note
            && ends.iter().all(|&(from, to)| from != node && to != node)
    };
    for note in 0..layer.len() {
        let Some(group) = diagram.nodes[note].group else {
            continue;
        };
        if !frame_note(note) {
            continue;
        }
        layer[note] = (0..layer.len())
            .filter(|&node| !frame_note(node) && diagram.inside(node, group))
            .map(|node| layer[node])
            .min()
            .unwrap_or(0);
    }
}

/// The rank of every step, and how many ranks there are: a step on its own is a rank, and so is
/// every set of `sets`. Ranks are numbered in the order of the first step of each, so that
/// without sets every step is its own rank under its own index.
fn ranks_of(nodes: usize, sets: &[Vec<usize>]) -> (Vec<usize>, usize) {
    let mut rank = vec![None; nodes];
    let mut count = 0;
    for node in 0..nodes {
        if rank[node].is_some() {
            continue;
        }
        match sets.iter().find(|set| set.contains(&node)) {
            Some(set) => {
                for member in set {
                    rank[*member] = Some(count);
                }
            }
            None => rank[node] = Some(count),
        }
        count += 1;
    }
    (
        rank.into_iter()
            .map(|rank| rank.expect("every step has a rank"))
            .collect(),
        count,
    )
}

/// The edges a depth-first search from every step in turn finds leading back to a step still on
/// its path: turning them around leaves no cycle. The search follows the main path first: it
/// begins where the main path begins and takes the edges of the main path (`main`) before the
/// others of a step, so that the main path runs along the flow whatever the order of the edges,
/// and it is the ways back to it that are turned around.
fn feedback_edges(nodes: usize, ends: &[(usize, usize)], main: &[bool]) -> Vec<bool> {
    let mut outgoing = vec![Vec::new(); nodes];
    for on_path in [true, false] {
        for (index, (from, to)) in ends.iter().enumerate() {
            if from != to && main[index] == on_path {
                outgoing[*from].push(index);
            }
        }
    }
    // A step the main path leaves but does not reach is where it begins.
    let leaves = |node: usize| (0..ends.len()).any(|edge| main[edge] && ends[edge].0 == node);
    let reaches = |node: usize| (0..ends.len()).any(|edge| main[edge] && ends[edge].1 == node);
    let heads = (0..nodes).filter(|node| leaves(*node) && !reaches(*node));
    // 0: not yet visited, 1: on the current path, 2: done.
    let mut state = vec![0_u8; nodes];
    let mut reversed = vec![false; ends.len()];
    for root in heads.chain(0..nodes) {
        if state[root] != 0 {
            continue;
        }
        state[root] = 1;
        let mut stack = vec![(root, 0)];
        while let Some((node, next)) = stack.last_mut() {
            let node = *node;
            if let Some(&edge) = outgoing[node].get(*next) {
                *next += 1;
                let to = ends[edge].1;
                match state[to] {
                    0 => {
                        state[to] = 1;
                        stack.push((to, 0));
                    }
                    1 => reversed[edge] = true,
                    _ => {}
                }
            } else {
                state[node] = 2;
                stack.pop();
            }
        }
    }
    reversed
}

/// The layer of every step: one after the latest of the steps before it, and a step that only
/// leads on, or that is `late`, placed just before the earliest step it leads to.
fn layers(nodes: usize, edges: &[Option<(usize, usize)>], late: &[bool]) -> Vec<usize> {
    let mut incoming = vec![0; nodes];
    let mut outgoing = vec![Vec::new(); nodes];
    for (from, to) in edges.iter().flatten() {
        incoming[*to] += 1;
        outgoing[*from].push(*to);
    }
    let mut layer = vec![0; nodes];
    let mut waiting = incoming.clone();
    let mut ready: BinaryHeap<Reverse<usize>> = (0..nodes)
        .filter(|node| incoming[*node] == 0)
        .map(Reverse)
        .collect();
    let mut sorted = Vec::with_capacity(nodes);
    while let Some(Reverse(node)) = ready.pop() {
        sorted.push(node);
        for &next in &outgoing[node] {
            layer[next] = layer[next].max(layer[node] + 1);
            waiting[next] -= 1;
            if waiting[next] == 0 {
                ready.push(Reverse(next));
            }
        }
    }
    for &node in sorted.iter().rev() {
        if (incoming[node] == 0 || late[node]) && !outgoing[node].is_empty() {
            layer[node] = outgoing[node]
                .iter()
                .map(|next| layer[*next])
                .min()
                .expect("a step that leads on has a next step")
                - 1;
        }
    }
    layer
}

/// Moves a step that hangs off a group from outside — its edges all lead into the group, or all
/// come from it, and only on one side — out of the layers the group spans, when that costs its
/// edges at most two layers: placed beside a wide frame, it would stand far from everything
/// else. Any other step stays where the layering put it, and so does a step that shares its rank.
fn pull_out_of_frames(diagram: &Diagram, edges: &[Option<(usize, usize)>], layer: &mut [usize]) {
    const MOST: usize = 2;
    let nodes = layer.len();
    let mut before = vec![Vec::new(); nodes];
    let mut after = vec![Vec::new(); nodes];
    for (from, to) in edges.iter().flatten() {
        after[*from].push(*to);
        before[*to].push(*from);
    }
    // A move can change the span of another group; a few rounds settle it.
    for _ in 0..4 {
        let mut moved = false;
        for group in 0..diagram.groups.len() {
            let inside: Vec<usize> = (0..nodes)
                .filter(|node| diagram.inside(*node, group))
                .collect();
            let (Some(first), Some(last)) = (
                inside.iter().map(|node| layer[*node]).min(),
                inside.iter().map(|node| layer[*node]).max(),
            ) else {
                continue;
            };
            for node in 0..nodes {
                if inside.contains(&node)
                    || layer[node] < first
                    || layer[node] > last
                    || diagram.ranks.iter().any(|set| set.contains(&node))
                {
                    continue;
                }
                let all_inside = |others: &[usize]| {
                    !others.is_empty() && others.iter().all(|other| inside.contains(other))
                };
                if after[node].is_empty()
                    && all_inside(&before[node])
                    && last + 1 - layer[node] <= MOST
                {
                    layer[node] = last + 1;
                    moved = true;
                } else if before[node].is_empty()
                    && all_inside(&after[node])
                    && first >= 1
                    && layer[node] + 1 - first <= MOST
                {
                    layer[node] = first - 1;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

/// Positions along one segment of a layer, as close to `targets` as `weights` ask while every
/// item keeps at least `gaps[i]` from the one before it (`gaps[0]` is unused) and, with `bounds`,
/// the segment stays between them. This is weighted isotonic regression: shifting each target by
/// the sum of the gaps before it turns the gaps into a plain order, which pooling adjacent
/// violators solves exactly.
pub(super) fn settle(
    targets: &[f64],
    weights: &[f64],
    gaps: &[f64],
    bounds: Option<(f64, f64)>,
) -> Vec<f64> {
    let mut offsets = Vec::with_capacity(targets.len());
    let mut offset = 0.0;
    for (index, gap) in gaps.iter().enumerate() {
        if index > 0 {
            offset += gap;
        }
        offsets.push(offset);
    }
    // Blocks of pooled values: weighted sum, weight, and how many items they hold.
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for ((target, weight), offset) in targets.iter().zip(weights).zip(&offsets) {
        blocks.push(((target - offset) * weight, *weight, 1));
        while blocks.len() > 1 {
            let last = blocks[blocks.len() - 1];
            let previous = blocks[blocks.len() - 2];
            if previous.0 / previous.1 <= last.0 / last.1 {
                break;
            }
            blocks.pop();
            let merged = blocks.last_mut().expect("two blocks were there");
            merged.0 += last.0;
            merged.1 += last.1;
            merged.2 += last.2;
        }
    }
    let mut positions = Vec::with_capacity(targets.len());
    for (sum, weight, count) in blocks {
        let value = sum / weight;
        let value = match bounds {
            Some((low, high)) => value.max(low).min(high - offset),
            None => value,
        };
        for _ in 0..count {
            let index = positions.len();
            positions.push(value + offsets[index]);
        }
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::{feedback_edges, layers, ranks_of, settle};

    #[test]
    fn steps_that_share_a_rank_count_as_one() {
        assert_eq!(ranks_of(3, &[]), (vec![0, 1, 2], 3));
        // Steps 3 and 1 share rank 1, numbered by step 1, the first of them.
        assert_eq!(ranks_of(4, &[vec![3, 1]]), (vec![0, 1, 2, 1], 3));
    }

    #[test]
    fn a_cycle_loses_the_edge_that_closes_it() {
        assert_eq!(
            feedback_edges(3, &[(0, 1), (1, 2), (2, 0)], &[false; 3]),
            [false, false, true]
        );
        assert_eq!(
            feedback_edges(2, &[(0, 1), (1, 1)], &[false; 2]),
            [false, false]
        );
    }

    #[test]
    fn the_main_path_runs_along_the_flow_whatever_the_order_of_the_edges() {
        // 0 → 1 → 2 → 3 is the main path; 0 → 2 skips a step and 3 → 1 leads back. Listed with
        // the skip first, a search in the order of the edges reaches 2 before 1, then 3 and from
        // there 1, and turns the main edge 1 → 2 around.
        let ends = [(0, 2), (3, 1), (0, 1), (1, 2), (2, 3)];
        assert_eq!(
            feedback_edges(4, &ends, &[false; 5]),
            [false, false, false, true, false]
        );
        // Following the main path first, only the way back is turned around.
        let main = [false, false, true, true, true];
        assert_eq!(
            feedback_edges(4, &ends, &main),
            [false, true, false, false, false]
        );
        // The search begins where the main path begins, not at the first step: step 0 leads into
        // the middle of the path 1 → 2 → 3, from whose end a way leads back to its start.
        let ends = [(0, 2), (3, 1), (1, 2), (2, 3)];
        assert_eq!(
            feedback_edges(4, &ends, &[false, false, true, true]),
            [false, true, false, false]
        );
    }

    #[test]
    fn a_step_lies_one_layer_after_its_latest_predecessor() {
        let edges = [Some((0, 1)), Some((1, 2)), Some((0, 2)), Some((3, 2))];
        // Step 3 only leads on, to step 2 in layer 2, so it sits in layer 1.
        assert_eq!(layers(4, &edges, &[false; 4]), [0, 1, 2, 1]);
    }

    #[test]
    fn settling_keeps_the_gaps_and_stays_as_close_as_it_can() {
        // Two items that both want 0 split the difference around it.
        assert_eq!(
            settle(&[0.0, 0.0], &[1.0, 1.0], &[0.0, 10.0], None),
            [-5.0, 5.0]
        );
        // A heavier item gets its way.
        assert_eq!(
            settle(&[0.0, 0.0], &[3.0, 1.0], &[0.0, 8.0], None),
            [-2.0, 6.0]
        );
        // Items already apart stay where they are; bounds pull them inside.
        assert_eq!(
            settle(&[0.0, 50.0], &[1.0, 1.0], &[0.0, 10.0], None),
            [0.0, 50.0]
        );
        assert_eq!(
            settle(&[0.0, 50.0], &[1.0, 1.0], &[0.0, 10.0], Some((5.0, 40.0))),
            [5.0, 40.0]
        );
    }
}

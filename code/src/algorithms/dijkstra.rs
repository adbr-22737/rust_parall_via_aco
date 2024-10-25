use crate::data_structures::{basic_directed_weighted_graph::BasicDirectedWeightedGraph, graph_path::GraphPath};

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::fmt::Debug;

/// structure for saving the nodes inside the priority queue
#[derive(Copy, Clone, PartialEq)]
struct State {
    pub cost: f32,
    pub position: usize,
}

impl Eq for State {}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        self.partial_cmp(other).unwrap()
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let Some(o) = other.cost.partial_cmp(&self.cost) else {return None;};
        Some(o.then_with(|| self.position.cmp(&other.position)))
    }
}


/// Implementation of Dijkstra's algorithm (_specifically **uniform cost search**_) for use on large graphs
/// 
/// # Sources
/// following [wikipedia](https://en.wikipedia.org/wiki/Dijkstra%27s_algorithm#Practical_optimizations_and_infinite_graphs) and [rust-lang](https://doc.rust-lang.org/std/collections/binary_heap/index.html)
/// 
/// # Notes
/// - N is the type of the node
pub fn dijkstra<N: Debug>(graph: &BasicDirectedWeightedGraph<N>, start_idx: usize, goal_idx: usize) -> Option<GraphPath> 
{
    let mut frontier = BinaryHeap::<State>::new();
    frontier.push(State{cost: 0.0, position: start_idx});
    let mut expanded = HashSet::<usize>::new();
    let mut prev = Vec::<Option<usize>>::with_capacity(graph.nodes.len());
    for _ in 0..graph.nodes.len() {
        prev.push(None);
    }

    while let Some(State {cost, position}) = frontier.pop() {

        if position == goal_idx {
            // get the path
            let mut path = Vec::<usize>::with_capacity(graph.nodes.len());
            let mut node = goal_idx;
            while let Some(p) = prev[node] {
                path.push(node);
                node = p;
            }
            // push the last node that had no predesessors
            path.push(node); // node == start_idx
            // reverse because we started at the goal node
            path.reverse();

            return Some(GraphPath { path });
        }

        expanded.insert(position);

        match graph.edges.row(position) {
            Ok((neighbor_indices, weights)) => {
                // iterate over all neighbors
                for (idx, w) in neighbor_indices.into_iter().zip(weights) {
                    let opt_weight = frontier.iter()
                            .find_map(|x| if x.position == *idx {Some(x.cost)} else {None});
                    
                    // neighbor not in expanded and (not in frontier or new smaller weight found)
                    let new_weight = cost + *w;
                    if expanded.get(idx).is_none() 
                            && (opt_weight.is_none() || opt_weight.unwrap() > new_weight) 
                        {
                        // cost of the current node + the edge weight (w)
                         frontier.push(State { cost: new_weight, position: *idx });
                         // update the predesessor of the neighbor to the current node
                         prev[*idx] = Some(position);
                    }
                }
            },
            Err(_) => {
                // do nothing (OutOfBounds or IndexNotFound -> assume no neighbors)},
            },
        }

    }

    // not found
    None
}

// procedure uniform_cost_search(start) is
//     node ← start
//     frontier ← priority queue containing node only
//     expanded ← empty set
//     do
//         if frontier is empty then
//             return failure
//         node ← frontier.pop()
//         if node is a goal state then
//             return solution(node)
//         expanded.add(node)
//         for each of node's neighbors n do
//             if n is not in expanded and not in frontier then
//                 frontier.add(n)
//             else if n is in frontier with higher cost
//                 replace existing node with n
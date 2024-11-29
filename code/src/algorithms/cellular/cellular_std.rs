use std::sync::{Arc, Barrier, RwLock};

use rand::{rngs::ThreadRng, seq::SliceRandom, thread_rng, Rng};

use crate::{algorithms::sequential_mmas::{compute_total, mmas_init_candidate_lists}, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cellular_aco, cellular_check_parameters, get_von_neumann_neighborhood_in_toroidal_grid, update_pheromones_on_tour_cellular};



/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with Rusts standard library
/// 
/// is based on Hyper cube framework
/// 
/// no re-initialization
/// 
/// no local search (for now)
/// 
/// # Input
/// - _num_iterations_: number of iterations when to stop
/// - _problem_: the problem (distance matrix) of a symmetric TSP
/// - _num_ants_: number of ants used to tackle the problem
/// - _alpha_: control influence of pheromone
/// - _beta_: control influence of heuristic (local problem information e.g. distances)
/// - _evaporation_: controls how much pheromone gets evaporated (=1 means no evaporation, =0 means all gets evaporated) -> needs to be in range \[0,1\] otherwise an Err is returned
/// - _len_candidate_list_: the length of the candidate list (closest neighbors per node that are considered during evaporation) -> is at most dim-1
/// 
/// # Result
/// - Ok(_): the global best found roundtrip as node indices 
/// - Err(_): if some errors occure 
/// 
/// # Recommended parameters (from paper)
/// 1. beta=5, alpha=5, m=60, evaporation=0.9, schedule_use_only_iteration_best, p_best=0.05 (not quite tmin=tmax/2n), candidate lsits of length 20
pub fn cellular_aco_std(
    nthreads: usize,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(Vec<usize>, usize), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    let ((rows,cols), (row_split, col_split)) = cellular_check_parameters(nthreads, evaporation, num_ants)?;

    let rows_per_thread = rows / row_split;
    let cols_per_thread = cols / col_split;

    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);
    let ref_candidates = &candidate_lists;

    let barrier = Barrier::new(nthreads);
    let ref_bar = &barrier;
    
    let cells_per_thread = rows_per_thread*cols_per_thread;
    let mut best_solutions: Vec<RwLock<Vec<(Vec<usize>, usize)>>> = Vec::with_capacity(nthreads);
    for _ in 0..nthreads {
        best_solutions.push(RwLock::new(Vec::with_capacity(cells_per_thread)));
    }
    let ref_solutions = &best_solutions;

    std::thread::scope(|scope| {
        

        let mut handles = Vec::with_capacity(nthreads);
        let mut i = 0usize;
        for _ in 0..row_split {
            for _ in 0..col_split {
                handles.push(scope.spawn(move || {
                    cellular_std_thread_main(
                        i,
                        rows, 
                        cols,
                        row_split,
                        col_split,
                        ref_bar,
                        ref_solutions,
                        num_iterations,
                        problem,
                        ref_candidates,
                        alpha,
                        beta,
                        evaporation,
                        use_early_stopping,
                    )
                }));
                i += 1;
            }
        }
        // join handles and get best solution
        if let Some(res) = handles.into_iter().filter_map(|h| match h.join() {
            Ok(r) => r.ok(),
            Err(_) => None,
        })
        .reduce(|a,b| if a.1 < b.1 {a} else {b}) {
            Ok(res)
        } else {
            Err("All threads produced errors.".to_string())
        }
    })
}

pub fn cellular_std_thread_main(
    thread_idx: usize,
    rows: usize,
    cols: usize,
    row_split: usize,
    col_split: usize,
    barrier: &Barrier,
    best_solutions: &Vec<RwLock<Vec<(Vec<usize>, usize)>>>,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    use_early_stopping: Option<usize>,
) -> Result<(Vec<usize>, usize), String> {
    // idea: 
    // split best solutions into nthreads separate vectors 
    // 1. variant: using an RwLock -> during iteration only the thread will need write access (-> threads don't block each other)
    //                             -> during finish_iteration the threads only read (need only a reference) -> don't block each other
    //                             -> needs Barrier for synchronization
    // 2. variant: give each thread its corresponding one -> use message passing to send neighborhood best
    //                             -> problem is, that a channel clones objects -> need extra memory and maybe slower becaus eof memcpy

    Err("Not implemented".to_string())
}


#[inline]
pub fn cellular_iterate(
    rng: &mut ThreadRng,
    pheromones: &Vec<UpperRowMatrix<f64>>,
    best_solutions: &mut Vec<(usize, Vec<usize>)>,
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64,
    beta: f64,
) -> Result<(), String> {
    let n = problem.dim();

    // for each ant
    for (ant, p) in pheromones.iter().enumerate() {
        // place in random start node
        let node = rng.gen_range(0..n);

        // wander around until all nodes visited (dim-times)
        // track travelled distance (tour length) and the tour
        let mut tour: Vec<usize> = vec![node];
        tour.reserve_exact(n);
        let mut tour_cost = 0usize;
        let mut visited = (0..n).map(|i| i == node).collect::<Vec<bool>>();

        // original implementation uses a "visited" Vec<bool> to keep track where the ant was and so that we don't need to call tour.contains so often
        for i in 0..(n-1) {
            let current_node = tour[i];
            let new_node = if candidate_lists[current_node].iter()    
                .all(|neighbor| visited[*neighbor]) 
            {
                // special case: if all from candidate list are done -> choose deterministically the one with highest prob
                // reserve index 0 for NOT_FOUND -> subtract -1 at the end
                let mut max_j = 0usize;
                let mut max_prob = 0f64;
                // denom not necessary because it's the same for all and we only care about the maximum
                for j in 0..n {
                    // current node also already visited
                    if visited[j] {continue;}

                    let new_prob = compute_total(p[[current_node, j]], problem[[current_node, j]], alpha, beta);
                    if new_prob > max_prob {
                        max_prob = new_prob;
                        // add 1 because 0 is reserved for NOT_FOUND
                        max_j = j+1;
                    }
                }
                if max_j == 0 {
                    return Err(format!("Couldn't find a next node outside the already visited nodes in the candidate list that wasn't visited. node={}, nth_visited_node={}, current_node={}", node, i, current_node));
                } else {
                    // subtract minus one because 0 is reserved for NOT_FOUND
                    max_j - 1
                }
            } else {
                // actually, only calculate the numerator because choose weighted handles it
                let probs = candidate_lists[current_node].iter()    
                    .filter_map(|neighbor| if visited[*neighbor] {None} else {
                        Some((*neighbor, compute_total(p[[current_node, *neighbor]], problem[[current_node, *neighbor]], alpha, beta)))
                    })
                    .collect::<Vec<(usize, f64)>>();
                // choose randomly
                let next_node = match probs.choose_weighted(rng, |(_, prob)| *prob) {
                    Ok((node, _)) => node, 
                    Err(e) => {return Err(format!("Error while choosing randomly the next node: {}, probs={:?}", e, probs));}
                };
                *next_node
            };
            // update the tour
            tour_cost += problem[[current_node, new_node]];
            tour.push(new_node);
            visited[new_node] = true;
        }
        // add the cost for returning to the start node
        tour_cost += problem[[tour[n-1], tour[0]]];

        // check if found tour is better than global best of this ant
        let (best_cost, best) = best_solutions.get_mut(ant).unwrap();
        if tour_cost < *best_cost {
            *best_cost = tour_cost;
            *best = tour;
        }

    }

    Ok(())
}

#[inline]
pub fn cellular_finish_iteration(
    pheromones: &mut Vec<UpperRowMatrix<f64>>,
    ant_grid_layout: (usize, usize),
    best_solutions: &Vec<(usize, Vec<usize>)>,
    evaporation: f64,
 ) {
    for (ant, p) in pheromones.iter_mut().enumerate() {
        // evaporate
        p.mult_scalar(evaporation);

        // find best solution in neighborhood
        let (grid_rows, grid_cols) = ant_grid_layout;
        let (_,neighborhood_best) = get_von_neumann_neighborhood_in_toroidal_grid(ant / grid_cols, ant % grid_cols, grid_rows, grid_cols).into_iter()
            .map(|i| best_solutions.get(i).unwrap())
            .reduce(|a,b| if a.0 < b.0 {a} else {b})
            .unwrap();  // there will always be 5 elements in the iterator...

        // cellular model always uses global best, but best one from every neighborhood
        update_pheromones_on_tour_cellular(neighborhood_best, p, evaporation);
    }
}
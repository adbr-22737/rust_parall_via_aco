use rand::{seq::SliceRandom, thread_rng, Rng};
use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};

use crate::{algorithms::sequential_mmas::{compute_total, mmas_init_candidate_lists}, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cellular_aco, cellular_check_parameters, get_von_neumann_neighborhood_in_toroidal_grid, update_pheromones_on_tour_cellular};


/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with Rayon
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
pub fn cellular_aco_rayon(
    nthreads: usize,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    // nthreads=1 for check_parameters because all ants are used and split between the threads dynamically (thread pool)
    let (ant_grid_layout, _) = cellular_check_parameters(1, evaporation, num_ants)?;

    // limit to specified number of threads
    if let Err(e) = rayon::ThreadPoolBuilder::new().num_threads(nthreads).build_global() {
        return Err(format!("Building a rayon thread pool with {} threads failed: {}", nthreads, e.to_string()));
    }

    let n = problem.dim();

    // initalize with 0.5 as usual with hyper cube framework
    // each ant has its own pheromones
    let mut pheromones = vec![UpperRowMatrix::<f64>::init(0.5, n); num_ants];

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);

    let mut best_solutions_improvement = vec![(usize::MAX, Vec::with_capacity(n), 0usize); num_ants];

    let mut stop_iter = 0usize;

    // start the iterations
    for iteration in 0..num_iterations {
        stop_iter = iteration;
        if let Some(k) = use_early_stopping {
            if best_solutions_improvement.iter().all(|(_,_,m)| *m >= k) {
                // eprintln!("Early stopping in iteration {}", iteration);
                break;
            }
        }

        cellular_rayon_iterate(&pheromones, &mut best_solutions_improvement, problem, &candidate_lists, alpha, beta)?;

        cellular_rayon_finish_iteration(&mut pheromones, ant_grid_layout, &best_solutions_improvement, evaporation);
    }

    // return global-best out of all ants
    if let Some((c,b, _)) = best_solutions_improvement.into_iter()
        .reduce(|a,b| if a.0 < b.0 {a} else {b}) 
    {
        Ok((stop_iter, (b, c)))
    } else {
        Err("No best solution could be found. This should never happen...".to_string())
    }

}


#[inline]
pub fn cellular_rayon_iterate(
    pheromones: &Vec<UpperRowMatrix<f64>>,
    best_solutions_improvement: &mut Vec<(usize, Vec<usize>, usize)>,
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64,
    beta: f64,
) -> Result<(), String> {
    let n = problem.dim();

    // for each ant
    if let Some(Some(err_message)) = best_solutions_improvement.par_iter_mut()
    .enumerate()
    .map(|(ant_idx, 
        (best_cost, best, iters_without_improvement),
    )| {
        let p = &pheromones[ant_idx];

        let mut rng = thread_rng();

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
                    return Some(format!("Couldn't find a next node outside the already visited nodes in the candidate list that wasn't visited. node={}, nth_visited_node={}, current_node={}", node, i, current_node));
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
                let next_node = match probs.choose_weighted(&mut rng, |(_, prob)| *prob) {
                    Ok((node, _)) => node, 
                    Err(e) => {return Some(format!("Error while choosing randomly the next node: {}, probs={:?}", e, probs));}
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
        if tour_cost < *best_cost {
            *best_cost = tour_cost;
            *best = tour;
            *iters_without_improvement = 0;
        } else {
            *iters_without_improvement += 1;
        }

        None
    })
    .find_any(|x| x.is_some()) {
        Err(err_message)
    } else {
        Ok(())
    }
     
}

#[inline]
pub fn cellular_rayon_finish_iteration(
    pheromones: &mut Vec<UpperRowMatrix<f64>>,
    ant_grid_layout: (usize, usize),
    best_solutions_improvement: &Vec<(usize, Vec<usize>, usize)>,
    evaporation: f64,
 ) {
    pheromones.par_iter_mut().enumerate().map(|(ant, p)| {
        // evaporate
        p.mult_scalar(evaporation);

        // find best solution in neighborhood
        let (grid_rows, grid_cols) = ant_grid_layout;
        let (_,neighborhood_best,_) = get_von_neumann_neighborhood_in_toroidal_grid(ant / grid_cols, ant % grid_cols, grid_rows, grid_cols).into_iter()
            .map(|i| &best_solutions_improvement[i])
            .reduce(|a,b| if a.0 < b.0 {a} else {b})
            .unwrap();  // there will always be 5 elements in the iterator...

        // cellular model always uses global best, but best one from every neighborhood
        update_pheromones_on_tour_cellular(neighborhood_best, p, evaporation);
    })
    .reduce(|| (), |a,_| a)
}
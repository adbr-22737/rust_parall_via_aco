use std::usize;

use rand::{rngs::ThreadRng, seq::SliceRandom, thread_rng, Rng};

use crate::data_structures::upper_row_matrix::UpperRowMatrix;

pub const SCHEDULE_DEFAULT:usize = 0;
pub const SCHEDULE_ONLY_ITERBEST: usize = 1;

pub fn get_schedule_from_idx(idx: usize) -> impl Fn(usize) -> bool {
    match idx {
        SCHEDULE_DEFAULT => default_schedule,
        SCHEDULE_ONLY_ITERBEST => schedule_use_only_iteration_best,
        _ => panic!("You have not given a valid idx for the schedule that should be used!"),
    }
}

pub fn schedule_use_only_iteration_best(_: usize) -> bool {
    false
}

/// schedule taken from ["Max-Min Ant System" form Thoams Stützle and Holger H. Hoos (2000)](https://doi.org/10.1016/S0167-739X(00)00043-1)
/// 
/// frequency of taking global best
/// - first 25 never
/// - every 5 for 25 to 75
/// - every 3 for 75 to 125
/// - every 2 for 125 to 250
/// - every iteration for over 250
/// 
/// # Returns 
/// - false if iteration-best should be used and true if global-best should be used
pub fn default_schedule(iteration: usize) -> bool {
    if iteration < 25 {
        false
    } else if iteration < 75 {
        (iteration - 25) % 5 == 0
    } else if iteration < 125 {
        (iteration - 75) % 3 == 0
    } else if iteration < 250 {
        (iteration - 125) % 2 == 0
    } else {
        true
    }   
}

pub fn check_bounds(pheromone: &mut f64, tmin: &f64, tmax: &f64) {
    if *pheromone < *tmin {
        *pheromone = *tmin;
    } else if *pheromone > *tmax {
        *pheromone = *tmax;
    }
}

pub fn update_pheromones_on_tour(tour: &Vec<usize>, tour_cost: usize, pheromones: &mut UpperRowMatrix<f64>, tmin: &f64, tmax: &f64) {
    let amt = 1.0/tour_cost as f64;
    for i in 0..(tour.len()-1) {
        pheromones[[tour[i], tour[i+1]]] += amt;
        check_bounds(&mut pheromones[[tour[i], tour[i+1]]], tmin, tmax);
    }
    // update the last connection from last node to first node
    pheromones[[tour[tour.len()-1], tour[0]]] += amt;
    check_bounds(&mut pheromones[[tour[tour.len()-1], tour[0]]], tmin, tmax);
}

/// constructs a nearest neighbor tour starting at a random node
/// this is mainly needed for computing the initial tmax
/// # Returns
/// the cost of the nearest_neighbor tour
pub fn nn_tour(problem: &UpperRowMatrix<usize>) -> usize {
    let mut rng = thread_rng();
    let n = problem.dim();
    let start = rng.gen_range(0..n);

    let mut cost = 0usize;
    let mut node = start;
    let mut visited = Vec::from_iter((0..n).map(|_| false));
    visited[start] = true;
    // iterate (n-1) times because after being on the start node we have n-1 left to be visited
    for _ in 0..(n-1) {
        // find nearest neighbor
        let mut nearest_d = usize::MAX;
        let mut nearest_neighbor = 0usize;

        for j in 0..n {
            // node == j not necessary to check because then visited[j] will be true and we skip it
            if /*node == j ||*/ visited[j] {continue;}
            // check if nearer
            if problem[[node,j]] < nearest_d {
                nearest_neighbor = j;
                nearest_d = problem[[node,j]]
            }
        }
        // update cost and node and set visited
        cost += nearest_d;
        node = nearest_neighbor;
        visited[nearest_neighbor] = true;
    }
    // add cost for returning to the start node
    cost += problem[[node, start]];

    cost
}

/// p_x = exp(log(0.05)/n);   
/// trail_min = 1. * (1. - p_x) / (p_x * (double)((nn_ants + 1) / 2));  
/// trail_max = 1. / ( (rho) * best_so_far_ant->tour_length );  
/// trail_0 = trail_max;  
/// trail_min = trail_max * trail_min; 
pub fn update_tmin_tmax(n: usize, len_candidate_list: usize, cost: usize, evaporation: f64, tmin: &mut f64, tmax: &mut f64) {
    let p_x = f64::exp(f64::ln(0.05) / n as f64);
    *tmax = 1.0 / ((1.0 - evaporation) * cost as f64);
    *tmin = *tmax * (1.0 - p_x) / (p_x * ((len_candidate_list + 1)/2) as f64);
}

/// heuristic like in ACOTSP by Stützle
pub fn heuristic(d: usize) -> f64 {
    1.0 / (d as f64 + 0.1)
}

pub fn compute_total(pheromone: f64, d: usize, alpha: f64, beta: f64) -> f64 {
    f64::MIN_POSITIVE + pheromone.powf(alpha) * heuristic(d).powf(beta)
}

/// performs sequential MMAS
/// 
/// **Formulas used for the pheromone range**:
/// - tmax = 1/(1-p) * 1/f(s^gb) is used (-> updates when new global best is found) where p is the evaporation factor (meaning during evaporation we calculate x *= evaporation)
/// - tmin = tmax (1-nthroot(p_best)) / ((n/2 - 1) (nthroot(p_best))) where for now p_best=0.05 instead of tmax/2n (correlates roughly to p_best=0.005) where n is the dimension (number of nodes) which is only used when local search is enabled which we don't support yet
/// 
/// dropped pheromone by best ant is 1/L where L is the tour length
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
/// - _schedule_: function for determining if iteration-best (returns false) or global-best (true) should be used given the current iteration
/// - _evaporation_: controls how much pheromone gets evaporated (=1 means no evaporation, =0 means all gets evaporated) -> needs to be in range \[0,1\] otherwise an Err is returned
/// - _len_candidate_list_: the length of the candidate list (closest neighbors per node that are considered during evaporation) -> is at most dim-1
/// - _use_callback_: optional vector where variables of interest are stored each iteration (tmin, tmax, global_best_cost, iteration_best_cost)
/// - _use_early_stopping_: optional parameter, if Some(k) then after k iterations without improvement of global_best_cost we stop even if we haven't reached _num_iterations_
/// 
/// # Result
/// - Ok(_): the global best found roundtrip as node indices 
/// - Err(_): if some errors occure 
/// 
/// # Recommended parameters (from paper)
/// 1. beta=2, alpha=1, m=n, evaporation=0.98 (0.9 also okay), schedule_use_only_iteration_best, p_best=0.05 (not quite tmin=tmax/2n), candidate lsits of length 20
/// 2. beta=2, alpha=1, m=25, evaporation=0.8, default_schedule, tmin=tmax/2n, candidate lsit of length 20, re-initialization when 50 iterations no improvements (not possible here)
/// 
/// # Recommended parameters (from my experiments)
/// - beta in range \[2,3\]
/// - alpha=1
/// - m=n or m=n/2 for larger instances
/// - evaporation=0.9
/// - candidate lists of length 10
/// - schedule: both are fine
pub fn seq_mmas(
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_use_global: impl Fn(usize)->bool, 
    evaporation: f64,
    len_candidate_list: usize,
    mut use_callback: Option<&mut Vec<(f64, f64, usize, usize)>>,
    use_early_stopping: Option<usize>,
) -> Result<(Vec<usize>, usize), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let mut rng = thread_rng();

    let n = problem.dim();

    // calculate original pheromone range
    // in [ACOTSP](http://www.aco-metaheuristic.org/aco-code/public-software.html) they do a random nearest neighbor tour and use 1/(rho * nn_tour()) for tmax
    let mut tmax = 1f64;
    let mut tmin = 0f64;
    update_tmin_tmax(n, len_candidate_list, nn_tour(problem), evaporation, &mut tmin, &mut tmax);

    // initalize with t_max
    let mut pheromones = UpperRowMatrix::<f64>::init(tmax, n);

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);

    // declare global best
    let mut global_best: Vec<usize> = vec![];
    global_best.reserve_exact(n);
    let mut global_best_cost = usize::MAX;

    let mut iters_without_improvement = 0usize;

    // start the iterations
    for iteration in 0..num_iterations {
        // quit early when no improvements
        if let Some(k) = use_early_stopping {
            if iters_without_improvement >= k {
                break;
            }
        }

        let (iteration_best_cost, iteration_best) = mmas_iterate(&mut rng, &pheromones, problem, &candidate_lists, num_ants, alpha, beta)?;

        // save variable parameters
        if let Some(ref mut v) = use_callback {
            v.push((tmin, tmax, global_best_cost, iteration_best_cost));
        }

        (global_best_cost, global_best) = mmas_finish_iteration(n, &mut pheromones, global_best, global_best_cost, iteration_best, iteration_best_cost, 
                iteration, evaporation, len_candidate_list, &schedule_use_global, &mut tmin, &mut tmax, &mut iters_without_improvement);

    }

    // return global-best
    Ok((global_best, global_best_cost))

}

// #[inline]
pub fn mmas_init_candidate_lists(
    problem: &UpperRowMatrix<usize>,
    len_candidate_list: usize,
) -> Vec<Vec<usize>> {
    let n = problem.dim();
    // define the candidate lists (indices of closest neighbors
    let mut candidate_lists = vec![vec![0usize; len_candidate_list]; n];

    // candidate lists are sorted 
    for i in 0..n {
        let mut v = vec![];
        v.reserve_exact(len_candidate_list);
        for j in 0..n {
            // filter out not connected nodes
            if i == j || problem[[i,j]] == 0 {continue;}

            v.push((j,problem[[i,j]]));
        }
        // sort by ascending distances, distance of zero is no problem because filtered out before
        v.sort_unstable_by(|(_,ad), (_,bd)| ad.cmp(bd));
        // keep only the nn best candidates
        v.truncate(len_candidate_list);
        // set the candiodate list of node i -> use the index of the neighbors...
        candidate_lists[i] = v.into_iter().map(|(j,_)| j).collect();
    }

    candidate_lists
}

// #[inline]
pub fn mmas_iterate(
    rng: &mut ThreadRng,
    pheromones: &UpperRowMatrix<f64>,
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    num_ants: usize,
    alpha: f64,
    beta: f64,
) -> Result<(usize, Vec<usize>), String> {
    let n = problem.dim();

    // declare iteration best
    let mut iteration_best: Vec<usize> = vec![];
    iteration_best.reserve_exact(n);
    let mut iteration_best_cost = usize::MAX;

    // for each ant
    for _ in 0..num_ants {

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

                    let new_prob = compute_total(pheromones[[current_node, j]], problem[[current_node, j]], alpha, beta);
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
                        Some((*neighbor, compute_total(pheromones[[current_node, *neighbor]], problem[[current_node, *neighbor]], alpha, beta)))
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

        // let check = visited.into_iter().all(|x| x);
        // if ! check {
        //     eprintln!("check failed");
        // }

        // check if found tour is better than iteration_best
        if tour_cost < iteration_best_cost {
            iteration_best = tour;
            iteration_best_cost = tour_cost;
        }

    }

    Ok((iteration_best_cost, iteration_best))
}

// #[inline]
pub fn mmas_finish_iteration(
    n: usize,
    mut pheromones: &mut UpperRowMatrix<f64>,
    mut global_best: Vec<usize>,
    mut global_best_cost: usize,
    iteration_best: Vec<usize>,
    iteration_best_cost: usize,
    iteration: usize,
    evaporation: f64,
    len_candidate_list: usize,
    schedule_use_global: &impl Fn(usize)->bool,
    tmin: &mut f64,
    tmax: &mut f64,
    iters_without_improvement: &mut usize,
) -> (usize, Vec<usize>) {
    // evaporate
    // original implementation evaporates everything and only evaporates the nn_list when local search is used
    pheromones.mult_scalar(evaporation);
    // for (i,clist) in candidate_lists.iter().enumerate() {
    //     for j in clist {
    //         pheromones[[i,*j]] *= evaporation;
    //         check_bounds(&mut pheromones[[i,*j]], &tmin, &tmax);
    //     }
    // }

    // update pheromone matrix based on schedule
    if schedule_use_global(iteration) && ! global_best.is_empty() {
        update_pheromones_on_tour(&global_best, global_best_cost, &mut pheromones, tmin, tmax);
    } else {
        update_pheromones_on_tour(&iteration_best, iteration_best_cost, &mut pheromones, tmin, tmax);
    }

    // DO THIS HERE BECAUSE OTHERWISE YOU HAVE TO DEAL WITH MOVED VALUES ETC
    // check if iteration-best is better than global-best and update if necessary
    // -> update t_min and t_max in this case
    if iteration_best_cost < global_best_cost {
        global_best = iteration_best;
        global_best_cost = iteration_best_cost;

        update_tmin_tmax(n, len_candidate_list, global_best_cost, evaporation, tmin, tmax);

        // found new best -> reset counter
        *iters_without_improvement = 0;
    } else {
        *iters_without_improvement += 1;
    }

    (global_best_cost, global_best)
}
use std::sync::{Barrier, RwLock};

use rand::thread_rng;

use crate::{algorithms::sequential_mmas::{get_schedule_from_idx, mmas_init_candidate_lists, mmas_iterate, nn_tour, seq_mmas, update_pheromones_on_tour}, data_structures::upper_row_matrix::UpperRowMatrix};


pub fn cgms_update_tmin_tmax(n: usize, cost: usize, evaporation: f64, tmin: &mut f64, tmax: &mut f64) {
    *tmax = 1.0 / ((1.0 - evaporation) * cost as f64);
    *tmin = *tmax / (2*n) as f64;
}

#[inline]
pub fn cgms_finish_iteration(
    n: usize,
    pheromones: &RwLock<UpperRowMatrix<f64>>,
    global_best: &RwLock<Vec<usize>>,
    global_best_cost: &RwLock<usize>,
    best: &mut Vec<usize>,
    best_cost: &mut usize,
    iteration_best: Vec<usize>,
    iteration_best_cost: usize,
    iteration: usize,
    evaporation: f64,
    schedule_use_global: &impl Fn(usize)->bool,
    tmin: &RwLock<f64>,
    tmax: &RwLock<f64>,
    iters_without_improvement: &RwLock<usize>,
) {
    // evaporate
    pheromones.write().unwrap().mult_scalar(evaporation);

    // update pheromone matrix based on schedule
    if schedule_use_global(iteration) && ! best.is_empty() {
        update_pheromones_on_tour(best, *best_cost, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    } else {
        update_pheromones_on_tour(&iteration_best, iteration_best_cost, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    }

    // update thread_best
    if iteration_best_cost < *best_cost {
        *best = iteration_best;
        *best_cost = iteration_best_cost;
    } 

    // update global_best
    if *best_cost < *global_best_cost.read().unwrap() {
        *global_best.write().unwrap() = best.clone();
        *global_best_cost.write().unwrap() = *best_cost;

        cgms_update_tmin_tmax(n, *best_cost, evaporation, &mut tmin.write().unwrap(), &mut tmax.write().unwrap());

        // found new best -> reset counter
        *iters_without_improvement.write().unwrap() = 0;
    } else {
        *iters_without_improvement.write().unwrap() += 1;
    }
}

/// performs coarse-grained master-slave with implicit master via shared memory
/// 
/// - p colonies on p processors that share same pheromone matrix
/// - matrix initialized by one thread
/// - after solution construction each colony updates pheromone matrix -> should converge p-times faster than sequential MMAS
/// - same parameters as in MMAS including update schedule, evaporation on adjacency lists only and 3-opt local search
///     - here, evaporation everywhere and no local search
/// - t_min = t_max / 2n & t_max = 1/(rho * L_best)
/// - they sued reinitialization
///     - not done here
/// - locked the whole matrix during updates
pub fn cgms_std_mmas(
    nthreads: usize,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_idx: usize, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let schedule_use_global = get_schedule_from_idx(schedule_idx);

    if nthreads < 1 {return seq_mmas(num_iterations, problem, num_ants, alpha, beta, &schedule_use_global, evaporation, len_candidate_list, None, use_early_stopping);}

    let n = problem.dim();

    let bar = Barrier::new(nthreads);

    let tmax = RwLock::new(1f64);
    let tmin = RwLock::new(0f64);
    cgms_update_tmin_tmax(n, nn_tour(problem), evaporation, &mut tmin.write().unwrap(), &mut tmax.write().unwrap());
    let lock_pheromones = RwLock::new(UpperRowMatrix::init(*tmax.read().unwrap(), n));

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);

    let lock_iwi = RwLock::new(0usize);

    let global_best = RwLock::new(Vec::<usize>::with_capacity(n));
    let global_best_cost = RwLock::new(usize::MAX);

    match std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(nthreads);
        for _ in 0..nthreads {
            handles.push(s.spawn(|| -> Result<usize, String> {
                // declare thread best
                let mut best: Vec<usize> = Vec::with_capacity(n);
                let mut best_cost = usize::MAX;

                let mut stop_iter = 0usize;

                // start the iterations
                for iteration in 0..num_iterations {
                    stop_iter = iteration;
                    // quit early when no improvements
                    if let Some(k) = use_early_stopping {
                        if *lock_iwi.read().unwrap() >= k {
                            eprintln!("Early stopping in iteration {iteration}");
                            break;
                        }
                    }

                    let (iteration_best_cost, iteration_best) = mmas_iterate(&mut thread_rng(), 
                        &lock_pheromones.read().unwrap(), problem, &candidate_lists, num_ants, alpha, beta)?;

                    bar.wait();

                    cgms_finish_iteration(n, &lock_pheromones, &global_best, &global_best_cost, &mut best, &mut best_cost, iteration_best, iteration_best_cost, 
                            iteration, evaporation, &schedule_use_global, &tmin, &tmax, &lock_iwi);

                    bar.wait();
                }

                Ok(stop_iter)
            }));
        }

        handles.into_iter().filter_map(|handle| if let Ok(r) = handle.join() {Some(r)} else {None}).reduce(|a,b| match (a,b) {
            (Err(e), _) => Err(e),
            (_, Err(e)) => Err(e),
            (Ok(x), Ok(y)) => Ok(usize::max(x, y)),
        })
    }) {
        Some(Ok(r)) => Ok((r, (global_best.read().unwrap().clone(), *global_best_cost.read().unwrap()))),
        Some(Err(e)) => Err(format!("At least one thread encountered an error: {e}")),
        None => Err("No thread could be joined successfully.".to_string()),
    }
}
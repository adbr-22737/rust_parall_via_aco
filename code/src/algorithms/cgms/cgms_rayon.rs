use std::{sync::{Barrier, RwLock}, usize};

use rand::thread_rng;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{algorithms::sequential_mmas::{get_schedule_from_idx, mmas_init_candidate_lists, mmas_iterate, nn_tour, seq_mmas}, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cgms_finish_iteration, cgms_finish_iteration_with_guard, cgms_update_tmin_tmax};



/// performs coarse-grained master-slave with implicit master via shared memory (Rayon)
/// 
/// like the implementation with std -> Rayon is just the framework for spawning the threads
/// 
/// -> **TODO**: other variant: take sequential mmas and do nthreads * iterations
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
pub fn cgms_rayon_simple_mmas(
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

    // limit to specified number of threads
    if let Err(e) = rayon::ThreadPoolBuilder::new().num_threads(nthreads).build_global() {
        return Err(format!("Building a rayon thread pool with {} threads failed: {}", nthreads, e.to_string()));
    }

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

    let scaled_k = if let Some(k) = use_early_stopping {k * nthreads} else {0usize};

    match (0..nthreads).into_par_iter()
        .map(|_| -> Result<usize, String> {
            // declare thread best
            let mut best: Vec<usize> = Vec::with_capacity(n);
            let mut best_cost = usize::MAX;

            let mut stop_iter = 0usize;

            // start the iterations
            for iteration in 0..num_iterations {
                stop_iter = iteration;
                // quit early when no improvements
                if let Some(_) = use_early_stopping {
                    if *lock_iwi.read().unwrap() >= scaled_k {
                        // eprintln!("Early stopping in iteration {iteration}");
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
        })
        .reduce(|| Ok(0), |a,b| match (a,b) {
            (Err(e), _) | (_, Err(e)) => Err(e),
            (Ok(x), Ok(y)) => Ok(usize::max(x, y)),
        })
    {
        Ok(r) => Ok((r, (global_best.read().unwrap().clone(), *global_best_cost.read().unwrap()))),
        Err(e) => Err(format!("At least one thread encountered an error: {e}")),
    }
}

// MMAS
// ----
// - global best and iteration best
// - each iteration each ant constructs solution -> iteration best
// - use global best or iteration best (depending on schedule) to update pheromone matrix
// - check if iteration best is better than global best and update
// -> if updated: update tmin and tmax
//
// cgms - standard version
// -----------------------
// - n colonies
// - each colony has own best (and best cost)
// - each iteration solution construction with shared pheromone matrix
// - check if this new solution (iteration best) is better than own best
// - check if own best is better than shared global best
// - use own global best or own iteration best (depending on schedule) to update shared pheromone matrix
// - update tmin and tmax if shared global best updated
//
// if colinies are labeled 0..n and would execute in this order every iteration, than this is the same as executing one colony n-times the iterations
// but each colony has its own best...
// -> since the update schedule changes the use of global best and iteration best, this might still be fine
// -> OR: save n best solutions and alternate the use of them 
// -> and: 1 iteration is now n iterations, just like with standard cgms (because of n parallel colonies) 
//
// cgms - new idea with nthreads x num_iterations iterations
// ---------------------------------------------------------
// - n best solutions (guarded by RwLocks)
// - perform n * num_iter iterations -> use the i % n best solution
// -> also really nice as a pipeline pattern (for ssp) 

/// performs coarse-grained master-slave with implicit master via shared memory (Rayon)
/// 
/// instead of n parallel colonies, n*num_iter iterations with alternating use of n best solutions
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
pub fn cgms_rayon_flattened_mmas(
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

    // limit to specified number of threads
    if let Err(e) = rayon::ThreadPoolBuilder::new().num_threads(nthreads).build_global() {
        return Err(format!("Building a rayon thread pool with {} threads failed: {}", nthreads, e.to_string()));
    }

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

    let bests: Vec<_> = (0..nthreads).into_iter().map(|_| RwLock::new((usize::MAX, Vec::<usize>::with_capacity(n)))).collect();

    let scaled_k = if let Some(k) = use_early_stopping {k * nthreads} else {0usize};

    let iter = RwLock::new(0usize);

    match (0..(nthreads * num_iterations)).into_par_iter()
        .map(|_| -> Result<usize, String> {
            // need to map back to original iteration space
            let iter_cntr = *iter.read().unwrap();
            *iter.write().unwrap() += 1;

            let iter_orig = iter_cntr / nthreads;

            let lock_best = &bests[iter_cntr % nthreads];

            // check for early stopping
            if let Some(_) = use_early_stopping {
                if *lock_iwi.read().unwrap() >= scaled_k {
                    return Ok(iter_orig);
                }
            }
            // construct solutions
            let (iteration_best_cost, iteration_best) = mmas_iterate(&mut thread_rng(), 
                &lock_pheromones.read().unwrap(), problem, &candidate_lists, num_ants, alpha, beta)?;
            bar.wait();
            
            // update
            cgms_finish_iteration_with_guard(n, &lock_pheromones, &global_best, &global_best_cost, &lock_best, iteration_best, iteration_best_cost, 
                iter_orig, evaporation, &schedule_use_global, &tmin, &tmax, &lock_iwi);
            bar.wait();
            
            // num_iterations because will reduce early stopping iteration with minimum (to find first early stopping)
            // and this is the maximum possible iteration
            Ok(num_iterations - 1)
        })
        .reduce(|| Ok(usize::MAX), |a,b| match (a,b) {
            (Err(e), _) | (_, Err(e)) => Err(e),
            (Ok(x), Ok(y)) => Ok(usize::min(x, y)),
        })
    {
        Ok(early) => Ok((early, (global_best.read().unwrap().clone(), *global_best_cost.read().unwrap()))),
        Err(e) => Err(format!("At least one thread encountered an error: {e}")),
    }
}
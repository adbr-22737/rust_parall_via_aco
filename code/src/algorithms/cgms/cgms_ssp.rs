use std::{sync::{Arc, Barrier, RwLock}, usize};

use rand::thread_rng;
use rust_spp::*;

use crate::{algorithms::sequential_mmas::{get_schedule_from_idx, mmas_init_candidate_lists, mmas_iterate, nn_tour, seq_mmas}, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cgms_finish_iteration_with_guard, cgms_update_tmin_tmax};


/// performs coarse-grained master-slave with implicit master via shared memory (rust-ssp)
/// 
/// instead of n parallel colonies, n*num_iter iterations with alternating use of n best solutions  
/// -> like rayon-flattened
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
pub fn cgms_ssp_mmas(
    nthreads: usize,
    num_iterations: usize,
    problem: UpperRowMatrix<usize>, 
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

    if nthreads < 1 {return seq_mmas(num_iterations, &problem, num_ants, alpha, beta, &schedule_use_global, evaporation, len_candidate_list, None, use_early_stopping);}

    let arc_problem = Arc::new(problem);

    let n = arc_problem.dim();

    let bar = Arc::new(Barrier::new(nthreads));

    let tmax = Arc::new(RwLock::new(1f64));
    let tmin = Arc::new(RwLock::new(0f64));
    cgms_update_tmin_tmax(n, nn_tour(&arc_problem), evaporation, &mut tmin.write().unwrap(), &mut tmax.write().unwrap());
    let lock_pheromones = Arc::new(RwLock::new(UpperRowMatrix::init(*tmax.read().unwrap(), n)));

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = Arc::new(mmas_init_candidate_lists(&arc_problem, len_candidate_list));

    let lock_iwi = Arc::new(RwLock::new(0usize));

    let global_best = Arc::new(RwLock::new(Vec::<usize>::with_capacity(n)));
    let global_best_cost = Arc::new(RwLock::new(usize::MAX));

    let bests: Vec<_> = (0..nthreads).into_iter().map(|_| Arc::new(RwLock::new((usize::MAX, Vec::<usize>::with_capacity(n))))).collect();

    let scaled_k = if let Some(k) = use_early_stopping {k * nthreads} else {0usize};

    let pipeline = pipeline!(
        parallel!(move |x: (
            usize, 
            Arc<RwLock<(usize, Vec<usize>)>>, 
            Arc<RwLock<usize>>, 
            Arc<RwLock<UpperRowMatrix<f64>>>, 
            Arc<UpperRowMatrix<usize>>,
            Arc<Vec<Vec<usize>>>,
            Arc<RwLock<Vec<usize>>>,
            Arc<RwLock<usize>>,
            Arc<RwLock<f64>>,
            Arc<RwLock<f64>>,
            Arc<Barrier>
        )| {
            let (
                iter_orig, 
                lock_best, 
                lock_iwi, 
                lock_pheromones, 
                arc_problem, 
                candidate_lists,
                global_best,
                global_best_cost,
                tmin,
                tmax,
                bar
            ) = x; 
            // check for early stopping
            if let Some(_) = use_early_stopping {
                if *lock_iwi.read().unwrap() >= scaled_k {
                    return Some(Ok(iter_orig));
                }
            }
            // construct solutions
            let (iteration_best_cost, iteration_best) = match mmas_iterate(&mut thread_rng(), 
                &lock_pheromones.read().unwrap(), &arc_problem, &candidate_lists, num_ants, alpha, beta) {
                    Ok(r) => r,
                    Err(e) => {return Some(Err(e));},
                };
            bar.wait();
            // update
            cgms_finish_iteration_with_guard(n, &lock_pheromones, &global_best, &global_best_cost, &lock_best, iteration_best, iteration_best_cost, 
                iter_orig, evaporation, &get_schedule_from_idx(schedule_idx), &tmin, &tmax, &lock_iwi);
            bar.wait();
            // no early stopping and no error -> return nothing
            None
        }, nthreads as i32),
        collect!()
    );

    for iter in 0..num_iterations {
        for lock_best in bests.iter() {
            if let Err(e) = pipeline.post((
                iter, 
                lock_best.clone(), 
                lock_iwi.clone(), 
                lock_pheromones.clone(), 
                arc_problem.clone(),
                candidate_lists.clone(),
                global_best.clone(),
                global_best_cost.clone(),
                tmin.clone(),
                tmax.clone(),
                bar.clone()
            )) {
                return Err(format!("Error when posting to pipeline: {:?}", e));
            }
        }
    }

    let stop_iter = pipeline.collect().into_iter().reduce(|a,b| match (a,b) {
        (Err(e), _) => Err(e),
        (_, Err(e)) => Err(e),
        (Ok(x), Ok(y)) => Ok(usize::min(x, y)),
    }).unwrap_or(Ok(num_iterations-1))?;

    let x = Ok((stop_iter, (global_best.read().unwrap().clone(), *global_best_cost.read().unwrap())));
    x
}
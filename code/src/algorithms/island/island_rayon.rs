use std::{iter::zip, sync::{atomic::{self, AtomicBool}, mpsc, Barrier}};

use rand::thread_rng;
use rayon::iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator};

use crate::{
    data_structures::upper_row_matrix::UpperRowMatrix, 
    algorithms::sequential_mmas::{
        get_schedule_from_idx, 
        mmas_finish_iteration, 
        mmas_init_candidate_lists, 
        mmas_iterate, 
        nn_tour, 
        seq_mmas, 
        update_tmin_tmax
    }
};



/// performs MMAS parallelized with the island model using a unidirectional ring topology and implemented with Rayon
/// 
/// # Input
/// - _nthreads_: specifies the number of htreads that should be used; if <= 1, sequential mmas will be executed
/// - _comm_: (intial_cooldown, frequency)
///     - intial_cooldown specifies how many intial iterations no communication should be performed
///     - frequency specifies after how many iterations the colonies should exchange their best solutions, should be > 0, if 0, an Err is returned
/// - _num_iterations_: number of iterations when to stop
/// - _problem_: the problem (distance matrix) of a symmetric TSP
/// - _num_ants_: number of ants used to tackle the problem
/// - _alpha_: control influence of pheromone
/// - _beta_: control influence of heuristic (local problem information e.g. distances)
/// - _schedule_: function for determining if iteration-best (returns false) or global-best (true) should be used given the current iteration
/// - _evaporation_: controls how much pheromone gets evaporated (=1 means no evaporation, =0 means all gets evaporated) -> needs to be in range \[0,1\] otherwise an Err is returned
/// - _len_candidate_list_: the length of the candidate list (closest neighbors per node that are considered during evaporation) -> is at most dim-1
/// - _use_early_stopping_: optional parameter, if Some(k) then after k iterations without improvement of global_best_cost we stop even if we haven't reached _num_iterations_
/// 
/// callbacks are not supported for parallel algorithms
/// 
/// # Result
/// - Ok(_): the global best found roundtrip as node indices 
/// - Err(_): if some errors occure 
/// 
/// # Further documentation
/// see for example [seq_mmas]
pub fn island_rayon_mmas_ring(
    nthreads: usize,
    comm: (usize, usize),
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_idx: usize, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(Vec<usize>, usize), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let (comm_initial, comm_frequency) = comm;

    if comm_frequency == 0 {return Err("The comm_frequency should be > 0. If you don't want the colonies to exchange information, use pir_<lib>_mmas instead".to_string());}

    if nthreads < 2 {
        eprintln!("Got number of threads less or equal to 1. Executing seq_mmas...");
        return seq_mmas(num_iterations, problem, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping);
    }

    // limit to specified number of threads
    if let Err(e) = rayon::ThreadPoolBuilder::new().num_threads(nthreads).build_global() {
        return Err(format!("Building a rayon thread pool with {} threads failed: {}", nthreads, e.to_string()));
    }

    let use_early_stopping = if let Some(k) = use_early_stopping {
        // start with should stop = true, because all should stop signals get && 
        Some((k, AtomicBool::new(true), Barrier::new(nthreads)))
    } else {
        None
    };

    let n = problem.dim();

    // === SETUP FOR ITERATION === 
    let problems = (0..nthreads).map(|_| problem);

    let (mut senders, mut receivers) = (Vec::with_capacity(nthreads), Vec::with_capacity(nthreads));
    let zero_sender = (0..nthreads).into_iter()
            .filter_map(|i| {
                let (t,r) = mpsc::channel::<(usize, Vec<usize>)>();
                receivers.push(r);
                // the sender of the first channel is used by the n-th thread to send data to the 1st thread -> therefore, move it at the end of senders / shift senders vector
                if i == 0 {
                    Some(t)
                } else {
                    senders.push(t);
                    None
                }
            })
            // we will definitely have exatly one sender here
            .reduce(|a,_| a).unwrap();
    // sender for receiver of 1st thread at the end -> is used by nth thread to send data
    senders.push(zero_sender);

    let problems_and_channels: Vec<_> = zip(problems, zip(senders, receivers)).collect();
    // ==========================

    let res = problems_and_channels.into_par_iter().enumerate().map(|(
        thread_idx, (
            problem, (
                send_to_succ, 
                recv_from_pred
            )
        )
    )| {
        let mut rng = thread_rng();

        // calculate original pheromone range
        // in [ACOTSP](http://www.aco-metaheuristic.org/aco-code/public-software.html) they do a random nearest neighbor tour and use 1/(rho * nn_tour()) for tmax
        let mut tmax = 1f64;
        let mut tmin = 0f64;
        update_tmin_tmax(n, len_candidate_list, nn_tour(problem), evaporation, &mut tmin, &mut tmax);

        // initalize with t_max
        let mut pheromones = UpperRowMatrix::<f64>::init(tmax, n);

        // define the candidate lists (indices of closest neighbors)
        let len_candidate_list = usize::min(len_candidate_list, n-1);
        let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);

        let schedule_use_global = get_schedule_from_idx(schedule_idx);

        // declare global best
        let mut global_best: Vec<usize> = Vec::with_capacity(n);
        let mut global_best_cost = usize::MAX;

        let mut iters_without_improvement = 0usize;

        // start the iterations
        for iteration in 0..num_iterations {
            // quit early when no improvements in all colonies
            // atomic bool starts at true
            if let Some((k, ref should_stop, ref bar)) = use_early_stopping {
                // current value && new should stop as one atomic operation
                should_stop.fetch_and(iters_without_improvement >= k, atomic::Ordering::Relaxed);
                // wait for all threads to have done this
                bar.wait();
                // check if stopping ok
                if should_stop.load(atomic::Ordering::Relaxed) {
                    eprintln!("{}: stopping in iteration {}", thread_idx, iteration);
                    break
                } 
                // reset to true for next time (only one thread needs to do this)
                if thread_idx == 0 {
                    should_stop.store(true, atomic::Ordering::Relaxed);
                }
            }

            let (iteration_best_cost, iteration_best) = match mmas_iterate(&mut rng, &pheromones, problem, &candidate_lists, num_ants, alpha, beta) {
                Ok(r) => r,
                Err(e) => {return Err(format!("{}: Error from mmas_iterate: {}", thread_idx, e));}
            };
            
            // no callbacks

            mmas_finish_iteration(n, &mut pheromones, &mut global_best, &mut global_best_cost, iteration_best, iteration_best_cost, 
                iteration, evaporation, len_candidate_list, &schedule_use_global, &mut tmin, &mut tmax, &mut iters_without_improvement);

            // check if communication
            if iteration > comm_initial && iteration % comm_frequency == 0 {
                // send
                if let Err(e) = send_to_succ.send((global_best_cost, global_best.clone())) {
                    return Err(format!("{}: Error when sending data to successor: {}", thread_idx, e.to_string()));
                }
                // receive
                match recv_from_pred.recv() {
                    Ok((c,t)) => if c < global_best_cost {
                        // update own global best if better
                        global_best_cost = c;
                        global_best = t;
                    },
                    Err(e) => {return Err(format!("{}: Error when receiving from predecessor: {}", thread_idx, e.to_string()));}
                }
                // sync iterations - probably not necessary...
                // sync_iter_bar.wait();
            }
        }

        Ok((global_best, global_best_cost))
    })
    .filter_map(|x| x.ok())
    .reduce(|| (vec![], usize::MAX), |a,b| if a.1 < b.1 {a} else {b});

    if res.0.is_empty() {
        Err("All threads produced errors.".to_string())
    } else {
        Ok(res)
    }
}

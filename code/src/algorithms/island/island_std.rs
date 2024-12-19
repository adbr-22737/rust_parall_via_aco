use std::{sync::{atomic::AtomicBool, mpsc, Arc, Barrier}, thread::scope};

use crate::{
    data_structures::upper_row_matrix::UpperRowMatrix, 
    algorithms::sequential_mmas::{
        get_schedule_from_idx, 
        seq_mmas, 
    }
};

use super::island_main_per_thread;



/// performs MMAS parallelized with the island model using a unidirectional ring topology and implemented with the standard library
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
/// see for example [`crate::algorithms::sequential_mmas::seq_mmas`]
pub fn island_std_mmas_ring(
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
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let (comm_initial, comm_frequency) = comm;

    if comm_frequency == 0 {return Err("The comm_frequency should be > 0. If you don't want the colonies to exchange information, use pir_<lib>_mmas instead".to_string());}

    if nthreads < 2 {
        eprintln!("Got number of threads less or equal to 1. Executing seq_mmas...");
        return seq_mmas(num_iterations, problem, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping);
    }

    // for early stopping
    let should_stop = Arc::new(AtomicBool::new(true)); // init to true because .fetch_and is applied and we want to stop if true
    let bar = Arc::new(Barrier::new(nthreads));

    // communication
    let (zero_tx, zero_rx) = mpsc::channel();
    // let sync_iter_bar = Arc::new(Barrier::new(nthreads));

    // spawn n threads -> use scope to make life easier
    let res = scope(|s| {
        let mut handles = vec![];
        // handle thread 0 extra (is the receiver)
        let ss_clone = should_stop.clone();
        let bar_clone = bar.clone();
        // comm
        let (next_tx,mut next_rx) = mpsc::channel(); 
        // let bc = sync_iter_bar.clone();
        handles.push(s.spawn(move || island_main_per_thread(
            // 1,
            // bc,
            0,
            comm_initial,
            comm_frequency,
            next_tx,
            zero_rx,
            num_iterations, 
            problem, 
            num_ants, 
            alpha, 
            beta, 
            schedule_idx, 
            evaporation, 
            len_candidate_list, 
            if let Some(k) = use_early_stopping {Some((k, &ss_clone, &bar_clone))} else {None}
        )));
        // other threads
        for i in 1..(nthreads-1) {
            let ss_clone = should_stop.clone();
            let bar_clone = bar.clone();
            // comm
            let (next_tx,new_next_rx) = mpsc::channel(); 
            // let bc = sync_iter_bar.clone();
            handles.push(s.spawn(move || island_main_per_thread(
                // (i+1) % nthreads,
                // bc,
                i,
                comm_initial,
                comm_frequency,
                next_tx,
                next_rx,
                num_iterations, 
                problem, 
                num_ants, 
                alpha, 
                beta, 
                schedule_idx, 
                evaporation, 
                len_candidate_list, 
                if let Some(k) = use_early_stopping {Some((k, &ss_clone, &bar_clone))} else {None}
            )));
            next_rx = new_next_rx;
        }
        // last thread
        let ss_clone = should_stop.clone();
        let bar_clone = bar.clone();
        // comm
        handles.push(s.spawn(move || island_main_per_thread(
            // 0,
            // sync_iter_bar,
            nthreads-1,
            comm_initial,
            comm_frequency,
            zero_tx,
            next_rx,
            num_iterations, 
            problem, 
            num_ants, 
            alpha, 
            beta, 
            schedule_idx, 
            evaporation, 
            len_candidate_list, 
            if let Some(k) = use_early_stopping {Some((k, &ss_clone, &bar_clone))} else {None}
        )));

        handles.into_iter()
        .filter_map(|handle| {
            match handle.join() {
                Ok(res) => res.ok(),
                Err(_) => None, //ignore any errors and use the results of the other threads, before: panic::resume_unwind(e),
            }
        }) 
        .reduce(|a, b| if b.1.1 < a.1.1 {b} else {a})
    });

    if let Some(r) = res {Ok(r)} else {Err("In all threads errors occured. Therefore, no solution can be given.".to_string())}

}

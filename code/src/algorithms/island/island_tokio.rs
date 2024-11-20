use std::{iter::zip, sync::{atomic::AtomicBool, mpsc, Arc, Barrier}};

use crate::{
    data_structures::upper_row_matrix::UpperRowMatrix, 
    algorithms::sequential_mmas::{
        get_schedule_from_idx, 
        seq_mmas, 
    }
};

use super::island_main_per_thread;



/// performs MMAS parallelized with the island model using a unidirectional ring topology and implemented with Tokio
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
pub fn island_tokio_mmas_ring(
    nthreads: usize,
    comm: (usize, usize),
    num_iterations: usize,
    problem: UpperRowMatrix<usize>, 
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
        return seq_mmas(num_iterations, &problem, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping);
    }

    let Ok(rt) = tokio::runtime::Builder::new_multi_thread().worker_threads(nthreads).build() else {
        return Err("Error during creation of tokio runtime.".to_string());
    };


    rt.block_on(async {
        let stop = Arc::new(AtomicBool::new(true));
        let bar = Arc::new(Barrier::new(nthreads));
        let problem = Arc::new(problem);
        let problems_stops_bars = (0..nthreads).map(|_| (problem.clone(), stop.clone(), bar.clone()));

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

        let problems_and_channels: Vec<_> = zip(problems_stops_bars, zip(senders, receivers)).collect();
        // ==========================

        let mut handles = Vec::with_capacity(nthreads);
        for (
            thread_idx, 
            (
                (
                    problem,
                    stop,
                    bar
                ), (
                    send_to_succ, 
                    recv_from_pred
                )
            )
        ) in problems_and_channels.into_iter().enumerate() {
            handles.push(tokio::spawn(async move {
                island_main_per_thread(
                    thread_idx, 
                    comm_initial, 
                    comm_frequency, 
                    send_to_succ, 
                    recv_from_pred, 
                    num_iterations, 
                    &problem, 
                    num_ants, 
                    alpha, 
                    beta, 
                    schedule_idx, 
                    evaporation, 
                    len_candidate_list, 
                    if let Some(k) = use_early_stopping {
                        Some((k, &stop, &bar))
                    } else {
                        None
                    }
                )
            }));
        } 
        let mut results = Vec::with_capacity(nthreads);
        for handle in handles {
            if let Ok(Ok(x)) = handle.await {
                results.push(x);
            }
        }
        
        if let Some(res) = results.into_iter().reduce(|a,b| if a.1 < b.1 {a} else {b}) {
            Ok(res)
        } else {
            Err("All threads produced errors.".to_string())
        }
    })
}

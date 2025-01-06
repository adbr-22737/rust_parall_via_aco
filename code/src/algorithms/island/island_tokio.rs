use std::{iter::zip, sync::{atomic::AtomicBool, Arc, Barrier}};

use rand::thread_rng;
use tokio::sync::{broadcast, mpsc};

use crate::{
    algorithms::sequential_mmas::{
        get_schedule_from_idx, mmas_finish_iteration, mmas_init_candidate_lists, mmas_iterate, nn_tour, seq_mmas, update_tmin_tmax 
    }, data_structures::upper_row_matrix::UpperRowMatrix
};

use super::island_main_per_thread;

pub fn island_tokio_std_mmas_ring(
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
) -> Result<(usize, (Vec<usize>, usize)), String> {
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
                    let (t,r) = std::sync::mpsc::channel::<(usize, Vec<usize>)>();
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
        
        if let Some(res) = results.into_iter().reduce(|a,b| if a.1.1 < b.1.1 {a} else {b}) {
            Ok(res)
        } else {
            Err("All threads produced errors.".to_string())
        }
    })
}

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
) -> Result<(usize, (Vec<usize>, usize)), String> {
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
        let (collect_tx, collect_rx) = mpsc::channel(nthreads);
        let (stop_tx, _) = broadcast::channel(nthreads);
        let problem = Arc::new(problem);
        let mut others = (1..nthreads)
                .map(|_| (problem.clone(), Err((collect_tx.clone(), stop_tx.subscribe()))))
                .collect::<Vec<_>>();
        let zero = (problem, Ok((collect_rx, stop_tx)));

        let (mut senders, mut receivers) = (Vec::with_capacity(nthreads), Vec::with_capacity(nthreads));
        let zero_sender = (0..nthreads).into_iter()
                .filter_map(|i| {
                    let (t,r) = mpsc::channel::<(usize, Vec<usize>)>(1);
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

        others.push(zero);
        let problems_and_channels: Vec<_> = zip(others, zip(senders, receivers)).collect();
        // ==========================

        let mut handles = Vec::with_capacity(nthreads);
        for (
            thread_idx, 
            (
                (
                    problem, 
                    stop_channels
                ), (
                    send_to_succ, 
                    recv_from_pred
                )
            )
        ) in problems_and_channels.into_iter().enumerate() {
            handles.push(tokio::task::spawn(island_tokio_main_per_thread(
                thread_idx, 
                nthreads,
                comm_initial, 
                comm_frequency, 
                send_to_succ, 
                recv_from_pred, 
                num_iterations, 
                problem, 
                num_ants, 
                alpha, 
                beta, 
                schedule_idx, 
                evaporation, 
                len_candidate_list, 
                if let Some(k) = use_early_stopping {
                    Some((k, stop_channels))
                } else {
                    None
                }
            )));
        } 
        let mut results = Vec::with_capacity(nthreads);
        for handle in handles {
            if let Ok(Ok(res)) = handle.await {
                results.push(res);
            }
        }
        
        if let Some(res) = results.into_iter().reduce(|a,b| if a.1.1 < b.1.1 {a} else {b}) {
            Ok(res)
        } else {
            Err("All threads produced errors.".to_string())
        }
    })
}

/// watch channel
/// - 0: from initialization
/// - 1: thread > 0 has sent NOT STOP
/// - 2: thread > 0 has sent STOP
/// - 3: thread = 0 said received
/// - 4: thread = 0 has sent NOT STOP
/// - 5: thread = 0 has sent STOP
pub async fn island_tokio_main_per_thread(
    thread_idx: usize,
    nthreads: usize,
    comm_initial: usize,
    comm_frequency: usize,
    send_to_succ: mpsc::Sender<(usize, Vec<usize>)>,
    mut recv_from_pred: mpsc::Receiver<(usize, Vec<usize>)>,
    num_iterations: usize,
    problem: Arc<UpperRowMatrix<usize>>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_idx: usize, 
    evaporation: f64,
    len_candidate_list: usize,
    mut use_early_stopping: Option<(usize, Result<(mpsc::Receiver<bool>, broadcast::Sender<bool>), (mpsc::Sender<bool>, broadcast::Receiver<bool>)>)>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    let problem = &problem;

    let n = problem.dim();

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
    let mut stop_iter = 0usize;

    // start the iterations
    for iteration in 0..num_iterations {
        stop_iter = iteration;
        // quit early when no improvements in all colonies
        // atomic bool starts at true
        if let Some((k, ref mut stop_channels)) = use_early_stopping {
            if match stop_channels {
                // "master"
                Ok((c_rx, s_tx)) => {
                    let mut stop = iters_without_improvement >= k;
                    // collect from (n-1) other threads
                    for _ in 1..nthreads {
                        let Some(b) = c_rx.recv().await else {
                            return Err(format!("{}: The collect channel has been dropped. Should not happen.", thread_idx));
                        };
                        stop = stop && b;
                    }
                    // send result
                    if let Err(e) = s_tx.send(stop) {
                        return Err(format!("{}: Error when sending: {}", thread_idx, e));
                    }
                    stop
                },
                // "slaves"
                Err((c_tx, s_rx)) => {
                    // send to master if stop
                    if let Err(e) = c_tx.send(iters_without_improvement >= k).await {
                        return Err(format!("{}: Error when sending: {}", thread_idx, e));
                    }
                    // receive if stop
                    match s_rx.recv().await {
                        Ok(stop) => stop,
                        Err(e) => {return Err(format!("{}: Error when receiving: {}", thread_idx, e));}
                    }
                }
            } {
                // eprintln!("{}: stopping in iteration {}", thread_idx, iteration);
                break;
            }
        }

        let (iteration_best_cost, iteration_best) = match mmas_iterate(&mut thread_rng(), &pheromones, problem, &candidate_lists, num_ants, alpha, beta) {
            Ok(r) => r,
            Err(e) => {return Err(format!("{}: Error from mmas_iterate: {}", thread_idx, e));}
        };
        
        // no callbacks

        mmas_finish_iteration(n, &mut pheromones, &mut global_best, &mut global_best_cost, iteration_best, iteration_best_cost, 
            iteration, evaporation, len_candidate_list, &schedule_use_global, &mut tmin, &mut tmax, &mut iters_without_improvement);

        // check if communication
        if iteration > comm_initial && iteration % comm_frequency == 0 {
            // send
            if let Err(e) = send_to_succ.send((global_best_cost, global_best.clone())).await {
                return Err(format!("{}: Error when sending to successor: {}", thread_idx, e));
            }
            // receive
            match recv_from_pred.recv().await {
                Some((c,t)) => if c < global_best_cost {
                    // update own global best if better
                    global_best_cost = c;
                    global_best = t;
                    iters_without_improvement = 0;
                },
                None => {return Err(format!("{}: Channel dropped. Should not happen.", thread_idx));}
            }
            // sync iterations - probably not necessary...
            // sync_iter_bar.wait();
        }
    }
    Ok((stop_iter, (global_best, global_best_cost)))
}
use std::{sync::{atomic::{self, AtomicBool}, mpsc::{self, Receiver, Sender, SyncSender}, Arc, Barrier}, thread::scope};

use rand::{seq::SliceRandom, thread_rng, Rng};

use crate::{compute_total, data_structures::upper_row_matrix::UpperRowMatrix, get_schedule_from_idx, nn_tour, seq_mmas, update_pheromones_on_tour, update_tmin_tmax};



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
/// see for example [seq_mmas]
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
) -> Result<(Vec<usize>, usize), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let (comm_initial, comm_frequency) = comm;

    if comm_frequency == 0 {return Err("The comm_frequency should be > 0. If you don't want the colonies to exchange information, use pir_<lib>_mmas instead".to_string());}

    if nthreads < 2 {
        eprintln!("Got number of threads less or equal to 1. Executing seq_mmas...");
        return seq_mmas(num_iterations, problem, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping);
    }

    // for early stopping
    let should_stop = Arc::new(AtomicBool::new(false));
    // bound of 0 to have a rendez-vous channel
    let (tx, rx) = mpsc::sync_channel(0);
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
        handles.push(s.spawn(move || island_std_mmas_main(
            // 1,
            // bc,
            comm_frequency,
            comm_initial,
            next_tx,
            zero_rx,
            num_iterations, 
            problem, 
            num_ants, 
            alpha, 
            beta, 
            get_schedule_from_idx(schedule_idx), 
            evaporation, 
            len_candidate_list, 
            if let Some(k) = use_early_stopping {Some((k, Err(rx), ss_clone, bar_clone))} else {None}
        )));
        // other threads
        for _ in 1..(nthreads-1) {
            let tx_clone = tx.clone();
            let ss_clone = should_stop.clone();
            let bar_clone = bar.clone();
            // comm
            let (next_tx,new_next_rx) = mpsc::channel(); 
            // let bc = sync_iter_bar.clone();
            handles.push(s.spawn(move || island_std_mmas_main(
                // (i+1) % nthreads,
                // bc,
                comm_frequency,
                comm_initial,
                next_tx,
                next_rx,
                num_iterations, 
                problem, 
                num_ants, 
                alpha, 
                beta, 
                get_schedule_from_idx(schedule_idx), 
                evaporation, 
                len_candidate_list, 
                if let Some(k) = use_early_stopping {Some((k, Ok(tx_clone), ss_clone, bar_clone))} else {None}
            )));
            next_rx = new_next_rx;
        }
        // last thread
        let tx_clone = tx.clone();
        let ss_clone = should_stop.clone();
        let bar_clone = bar.clone();
        // comm
        handles.push(s.spawn(move || island_std_mmas_main(
            // 0,
            // sync_iter_bar,
            comm_frequency,
            comm_initial,
            zero_tx,
            next_rx,
            num_iterations, 
            problem, 
            num_ants, 
            alpha, 
            beta, 
            get_schedule_from_idx(schedule_idx), 
            evaporation, 
            len_candidate_list, 
            if let Some(k) = use_early_stopping {Some((k, Ok(tx_clone), ss_clone, bar_clone))} else {None}
        )));

        handles.into_iter()
        .filter_map(|handle| {
            match handle.join() {
                Ok(res) => res.ok(),
                Err(_) => None, //ignore any errors and use the results of the other threads, before: panic::resume_unwind(e),
            }
        }) 
        .reduce(|a, b| if b.1 < a.1 {b} else {a})
    });

    if let Some(r) = res {Ok(r)} else {Err("In all threads errors occured. Therefore, no solution can be given.".to_string())}

}

/// using Result in use_early_stopping to switch between sender and receiver
fn island_std_mmas_main(
    // successor: usize,
    //sync_iter_bar: Arc<Barrier>,
    comm_frequency: usize,
    comm_initial_cooldown: usize,
    suc_send: Sender<(usize, Vec<usize>)>,
    pre_recv: Receiver<(usize, Vec<usize>)>,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_use_global: impl Fn(usize)->bool, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<(usize, Result<SyncSender<bool>, Receiver<bool>>, Arc<AtomicBool>, Arc<Barrier>)>,
) -> Result<(Vec<usize>, usize), String> {
    let mut rng = thread_rng();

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

    // declare global best
    let mut global_best: Vec<usize> = vec![];
    global_best.reserve_exact(n);
    let mut global_best_cost = usize::MAX;

    let mut iters_without_improvement = 0usize;

    // start the iterations
    for iteration in 0..num_iterations {
        // quit early when no improvements in all colonies
        // atomic bool starts at true
        if let Some((k, ref r, ref atomic_stop, ref bar)) = use_early_stopping {
            match r {
                Ok(sender) => match sender.send(iters_without_improvement >= k) {
                    Ok(()) => (), 
                    Err(e) => {return Err(format!("The receiver was dropped. This should not happen: {}", e.to_string()));}
                },
                // empty iterator returns true, meaning all senders have been dropped/stopped (but should not happen)
                Err(receiver) => {
                    atomic_stop.store(iters_without_improvement >= k && receiver.iter().all(|x| x), atomic::Ordering::Relaxed);
                }
            }
            // synchronize to ensure that the atomic bool has been set
            bar.wait();
            if atomic_stop.load(atomic::Ordering::Relaxed) {
                break;
            }
        }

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
                    let next_node = match probs.choose_weighted(&mut rng, |(_, prob)| *prob) {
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

        // no callbacks

        // evaporate
        // original implementation evaporates everything and only evaporates the nn_list when local search is used
        pheromones.mult_scalar(evaporation);

        // update pheromone matrix based on schedule
        if schedule_use_global(iteration) && ! global_best.is_empty() {
            update_pheromones_on_tour(&global_best, global_best_cost, &mut pheromones, &tmin, &tmax);
        } else {
            update_pheromones_on_tour(&iteration_best, iteration_best_cost, &mut pheromones, &tmin, &tmax);
        }

        // DO THIS HERE BECAUSE OTHERWISE YOU HAVE TO DEAL WITH MOVED VALUES ETC
        // check if iteration-best is better than global-best and update if necessary
        // -> update t_min and t_max in this case
        if iteration_best_cost < global_best_cost {
            global_best = iteration_best;
            global_best_cost = iteration_best_cost;

            update_tmin_tmax(n, len_candidate_list, global_best_cost, evaporation, &mut tmin, &mut tmax);

            // found new best -> reset counter
            iters_without_improvement = 0;
        } else {
            iters_without_improvement += 1;
        }

        // check if communication
        if iteration > comm_initial_cooldown && iteration % comm_frequency == 0 {
            // send
            if let Err(e) = suc_send.send((global_best_cost, global_best.clone())) {
                return Err(format!("Error when sending data to successor: {}", e.to_string()));
            }
            // receive
            match pre_recv.recv() {
                Ok((c,t)) => if c < global_best_cost {
                    // update own global best if better
                    global_best_cost = c;
                    global_best = t;
                },
                Err(e) => {return Err(format!("Error when receiving from predecessor: {}", e.to_string()));}
            }
            // sync iterations - probably not necessary...
            // sync_iter_bar.wait();
        }
    }

    // return global-best
    Ok((global_best, global_best_cost))
}
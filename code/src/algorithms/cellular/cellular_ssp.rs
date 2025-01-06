use std::sync::{atomic::{self, AtomicBool}, Arc, Barrier, RwLock};

use rand::{seq::SliceRandom, thread_rng, Rng};
use rust_spp::*;

use crate::{algorithms::sequential_mmas::{compute_total, mmas_init_candidate_lists}, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cellular_aco, cellular_check_parameters, cellular_iterate, get_von_neumann_neighborhood_in_toroidal_grid, get_von_neumann_neighborhood_in_toroidal_grid_with_wrap_around, update_pheromones_on_tour_cellular};


/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with rust-ssp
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
pub fn cellular_aco_ssp_splitup(
    nthreads: usize,
    num_iterations: usize,
    problem: UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, &problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    // nthreads = 1 because we don't split the grid among the threads into equal regions
    let ((rows, cols), (row_split, col_split)) = cellular_check_parameters(nthreads, evaporation, num_ants)?;
    let (rows_per_thread, cols_per_thread) = (rows / row_split, cols / col_split);
    let cells_per_thread = rows_per_thread*cols_per_thread; // equivalent to num_ants / nthreads

    let n = problem.dim();

     // =========== IDEA =============
    // in each iteration
    // each ant has to...
    // 1. find a solution and update its global best & iters_without_improvement if better  -  INDEPENDENT, WRITE (global best and iters_...), READ (PHEROMONES)
    // 2. wait for all other ants / at least neighbors to have done this                    -  needs some kind of barrier / vector with iteration number in it
    // 3. pull best solutions from neighbors                                                -  READ ACCESS TO OTHER PHEROMONES
    // 4. figure out best one and update pheromones                                         -  INDEPENDENT, WRITE (PHEROMONES)
    //
    // -> making this in a pipeline is hard because of the waiting for other ants...
    // -> solution could be to just take what we have & check that we at least have a solution (important for first iteration)
    //
    // THIS IS USED HERE: 
    //   alternatively, a pipeline in which each thread has its own mini-matrix could be done...
    // ==============================

    // --- INITIALIZATION ---

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(&problem, len_candidate_list);

    let arc_problem_candidates = Arc::new((problem, candidate_lists));

    let pheromones = vec![vec![UpperRowMatrix::init(0.5f64, n); cells_per_thread]; nthreads];
    // wrap pheromones inside locks because sometimes write access is needed
    // each mini-matrix is locked seperately to allow for threads to do things independently -> nthreads locks
    let lock_pheromones = Arc::new(pheromones.into_iter().map(|x| RwLock::new(x)).collect::<Vec<_>>());

    let best_solutions = vec![vec![(usize::MAX, Vec::<usize>::with_capacity(n)); cells_per_thread]; nthreads];
    let lock_bests = Arc::new(best_solutions.into_iter().map(|x| RwLock::new(x)).collect::<Vec<_>>());

    let barrier = Barrier::new(nthreads);
    let arc_barrier = Arc::new(barrier);
    
    let should_stop = AtomicBool::new(true);
    let arc_should_stop = Arc::new(should_stop);

    // -----------------------

    // --- setting up pipeline ---

    let pipeline = pipeline!(
        parallel!(move |x: (
            usize, 
            Arc<(UpperRowMatrix<usize>, Vec<Vec<usize>>)>, 
            Arc<Vec<RwLock<Vec<UpperRowMatrix<f64>>>>>, 
            Arc<Vec<RwLock<Vec<(usize, Vec<usize>)>>>>,
            Arc<Barrier>,
            Arc<AtomicBool>,
        )| {
            let (thread_idx, problem_candidates, all_pheromones, all_bests, barrier, should_stop) = x;
            let problem = &problem_candidates.0;
            let candidates = &problem_candidates.1;

            // keep track of ants in own mini-matrix
            let mut iters_without_improvement = vec![0usize; cells_per_thread];
            let mut rng = thread_rng();
            let thread_neighborhood = get_von_neumann_neighborhood_in_toroidal_grid(thread_idx / col_split, thread_idx % col_split, row_split, col_split);

            let mut stop_iter = 0usize;

            for iteration in 0..num_iterations {
                stop_iter = iteration;
                // check for early stopping
                if let Some(k) = use_early_stopping {
                    should_stop.fetch_and(iters_without_improvement.iter().all(|x| *x >= k), atomic::Ordering::Relaxed);
                    barrier.wait();
                    if should_stop.load(atomic::Ordering::Relaxed) {
                        // eprintln!("{}: stopping in iteration {}", thread_idx, iteration);
                        break
                    } 
                    barrier.wait();
                    if thread_idx == 0 {
                        should_stop.store(true, atomic::Ordering::Relaxed);
                    }
                }

                // for each ant: construct solution & check if better
                if let Err(e) = cellular_iterate(
                    &mut rng, 
                    all_pheromones[thread_idx].read().unwrap().as_ref(), 
                    all_bests[thread_idx].write().unwrap().as_mut(), 
                    problem, 
                    candidates, 
                    alpha, 
                    beta, 
                    &mut iters_without_improvement
                ) {
                    return Some(Err(e));
                }

                // wait for other threads
                barrier.wait();

                // for each ant: gather best solutions in neighborhood & update pheromones
                for (ant, p) in all_pheromones[thread_idx].write().unwrap().iter_mut().enumerate() {
                    // evaporate
                    p.mult_scalar(evaporation);
            
                    // find best solution in neighborhood
                    let (matrix_idx,best_thread_matrix) = get_von_neumann_neighborhood_in_toroidal_grid_with_wrap_around(
                        ant / cols_per_thread, 
                        ant % cols_per_thread, 
                        rows_per_thread, 
                        cols_per_thread
                    ).into_iter()
                        // to get neighboring threads when we are on a boundary
                        .zip(thread_neighborhood)
                        // get read access to potentially neighboring threads
                        .map(|((cell_idx,wrapped), neighboring_thread)| if wrapped {
                            (cell_idx, all_bests[neighboring_thread].read().unwrap())
                        } else {
                            (cell_idx, all_bests[thread_idx].read().unwrap())
                        })
                        // reduce based on minimal cost
                        .reduce(|(ai,a),(bi,b)| if a.get(ai).unwrap().0 < b.get(bi).unwrap().0 {(ai,a)} else {(bi,b)})
                        .unwrap();  // there will always be 5 elements in the iterator...
            
                    // cellular model always uses global best, but best one from every neighborhood
                    // what really is returned is the matrix of the best thread and the index inside it
                    let (_, nb) = &best_thread_matrix[matrix_idx];
                    update_pheromones_on_tour_cellular(nb, p, evaporation);
                }

                // wait for all to have done this -> deadlocks otherwise
                barrier.wait();
            }

            // find best solution in threads mini-matrix and return it
            {
                let guard = all_bests[thread_idx].read().unwrap();
                if let Some(thread_best) = guard.iter().reduce(|a,b| if a.0 < b.0 {a} else {b}) {
                    Some(Ok((stop_iter, (thread_best.1.clone(), thread_best.0))))
                } else {
                    Some(Err(format!("{}: Reducing of best solutions failed", thread_idx)))
                }
            }
        }, nthreads as i32),
        collect!()
    );

    // ---------------------------

    // --- POSTING STUFF TO PIPELINE ---
    for thread_idx in 0..nthreads {
        if let Err(e) = pipeline.post((thread_idx, arc_problem_candidates.clone(), lock_pheromones.clone(), lock_bests.clone(), arc_barrier.clone(), arc_should_stop.clone())) {
            return Err(format!("Posting to pipeline failed: {:?}", e));
        }
    } 
    // ---------------------------------

    // --- COLLECTING BEST SOLUTION FROM EACH THREAD ---
    let results = pipeline.collect();
    if let Some(Err(e)) = results.iter().filter(|x| x.is_err()).reduce(|a,_| a) {
        Err(format!("Error in pipeline occured: {}", e))
    }
    else {
        match results.into_iter().filter_map(|x| x.ok()).reduce(|a,b| if a.1.1 < b.1.1 {a} else {b}) {
            Some(r) => Ok(r),
            None => Err("For an unexpected reason the iterator containing the results of all threads was empty.".to_string())
        }
    }
    // -------------------------------------------------
}


/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with rust-ssp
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
pub fn cellular_aco_ssp_all_in_pipeline(
    nthreads: usize,
    num_iterations: usize,
    problem: UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, &problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    // nthreads = 1 because we don't split the grid among the threads into equal regions
    let (ant_grid_layout, _) = cellular_check_parameters(1, evaporation, num_ants)?;

    let n = problem.dim();

     // =========== IDEA =============
    // in each iteration
    // each ant has to...
    // 1. find a solution and update its global best & iters_without_improvement if better  -  INDEPENDENT, WRITE (global best and iters_...), READ (PHEROMONES)
    // 2. wait for all other ants / at least neighbors to have done this                    -  needs some kind of barrier / vector with iteration number in it
    // 3. pull best solutions from neighbors                                                -  READ ACCESS TO OTHER PHEROMONES
    // 4. figure out best one and update pheromones                                         -  INDEPENDENT, WRITE (PHEROMONES)
    //
    // -> making this in a pipeline is hard because of the waiting for other ants...
    // -> solution could be to just take what we have & check that we at least have a solution (important for first iteration)
    // ==============================

    // initalize with 0.5 as usual with hyper cube framework
    // each ant has its own pheromones
    let pheromones = vec![UpperRowMatrix::<f64>::init(0.5, n); num_ants].into_iter()
        .map(|x| Arc::new(RwLock::new(x)))
        .collect::<Vec<_>>();
    //let arc_pheromones = Arc::new(pheromones);

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(&problem, len_candidate_list);

    let best_solutions_improvement = vec![((usize::MAX, Vec::with_capacity(n)), 0usize); num_ants].into_iter()
        .map(|x| RwLock::new(x))
        .collect::<Vec<_>>();
    let arc_bests_improve = Arc::new(best_solutions_improvement);

    let iteration_done = Arc::new(RwLock::new(vec![0usize;num_ants]));

    // PIPELINE SETUP
    let iterate_pipeline = pipeline!(
        parallel!(move |x: (usize, Arc<RwLock<Vec<usize>>>, (Arc<(UpperRowMatrix<usize>, Vec<Vec<usize>>)>, Arc<RwLock<UpperRowMatrix<f64>>>, Arc<Vec<RwLock<((usize, Vec<usize>), usize)>>>))| {
            let (ant_idx, iter_done, (arc, pheromones, bests_improve)) = x;
            let r = cellular_ssp_iterate_ant_and_exchange(
                ant_idx,
                iter_done, 
                pheromones,
                bests_improve,
                &arc.0,
                &arc.1,
                alpha,
                beta,
                evaporation,
                ant_grid_layout
            );
            r.err()
        }, nthreads as i32),
        collect!()
    );

    // ITERATE
    let arc_problem_candidates = Arc::new((problem, candidate_lists));
    let mut stop_iter = 0usize;

    for iteration in 0..num_iterations {
        stop_iter = iteration;
        // potential early stopping
        if let Some(k) = use_early_stopping {
            if arc_bests_improve.iter().all(|m| m.read().unwrap().1 >= k) {
                // eprintln!("Early stopping in iteration {}", iteration);
                break;
            }
        }

        // parallel iterate
        for (ant_idx, p) in pheromones.iter().enumerate() {
            if let Err(e) = iterate_pipeline.post((ant_idx, iteration_done.clone(), (arc_problem_candidates.clone(), p.clone(), arc_bests_improve.clone()))) {
                return Err(format!("Error in iteration {} when posting to pipeline: {:?}", iteration, e));
            }
        }

    }
    // eprint!("\r");

    if let Some(err) = iterate_pipeline.collect().into_iter().reduce(|a,_| a) {
        return Err(format!("An error occured in the pipeline: {}", err));
    }

    // eprintln!("{:?}", iteration_done.read().unwrap());

    // return global-best out of all ants
    if let Some(mutex) = arc_bests_improve.iter()
        .reduce(|a,b| if a.read().unwrap().0.0 < b.read().unwrap().0.0 {a} else {b}) 
    {
        let guard = mutex.read().unwrap();
        Ok((stop_iter, (guard.0.1.clone(), guard.0.0)))
    } else {
        Err("No best solution could be found. This should never happen...".to_string())
    }

}

#[inline]
pub fn cellular_ssp_iterate_ant_and_exchange(
    ant_idx: usize,
    iter_done: Arc<RwLock<Vec<usize>>>,
    pheromones: Arc<RwLock<UpperRowMatrix<f64>>>,
    bests_improve: Arc<Vec<RwLock<((usize, Vec<usize>), usize)>>>,
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64,
    beta: f64,
    evaporation: f64,
    ant_grid_layout: (usize, usize),
) -> Result<(), String> {
    let mut rng = thread_rng();
    let n = problem.dim();

    // place in random start node
    let node = rng.gen_range(0..n);

    // wander around until all nodes visited (dim-times)
    // track travelled distance (tour length) and the tour
    let mut tour: Vec<usize> = vec![node];
    tour.reserve_exact(n);
    let mut tour_cost = 0usize;
    let mut visited = (0..n).map(|i| i == node).collect::<Vec<bool>>();

    // let p_read = pheromones.read().unwrap();// {
    //     Ok(g) => g,
    //     Err(e) => {return Err(format!("Error when reading the pheromones of ant {}: {}", ant_idx, e.to_string()));}
    // };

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

                let new_prob = compute_total(pheromones.read().unwrap()[[current_node, j]], problem[[current_node, j]], alpha, beta);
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
                    Some((*neighbor, compute_total(pheromones.read().unwrap()[[current_node, *neighbor]], problem[[current_node, *neighbor]], alpha, beta)))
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
    // drop(p_read);

    // add the cost for returning to the start node
    tour_cost += problem[[tour[n-1], tour[0]]];

    // check if found tour is better than global best of this ant
    {
        let mut guard = bests_improve[ant_idx].write().unwrap();// {
        //     Ok(g) => g,
        //     Err(e) => {return Err(format!("Error when gaining write access to best solutions: {}", e.to_string()));}
        // };
        if tour_cost < guard.0.0 {
            guard.0.0 = tour_cost;
            guard.0.1 = tour;
            guard.1 = 0;
        } else {
            guard.1 += 1;
        }
    }

    {
        iter_done.write().unwrap()[ant_idx] += 1;
    }

    // === finish iteration ===

    // evaporate
    {
        pheromones.write().unwrap().mult_scalar(evaporation);
    }
    // find best solution in neighborhood
    let (grid_rows, grid_cols) = ant_grid_layout;
    let best = get_von_neumann_neighborhood_in_toroidal_grid(ant_idx / grid_cols, ant_idx % grid_cols, grid_rows, grid_cols)
        .into_iter()
        .map(|i| bests_improve.get(i).unwrap())
        .reduce(|a,b| if a.read().unwrap().0.0 < b.read().unwrap().0.0 {a} else {b})
        .unwrap();  // there will always be 5 elements in the iterator...

    // cellular model always uses global best, but best one from every neighborhood
    {
        let mut p = pheromones.write().unwrap();
        update_pheromones_on_tour_cellular(&best.read().unwrap().0.1, &mut p, evaporation);
    }

    Ok(())
}

/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with rust-ssp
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
pub fn cellular_aco_ssp_only_construction(
    should_wait_for_all: bool,
    nthreads: usize,
    num_iterations: usize,
    problem: UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, &problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    // nthreads = 1 because we don't split the grid among the threads into equal regions
    let (ant_grid_layout, _) = cellular_check_parameters(1, evaporation, num_ants)?;

    let n = problem.dim();

     // =========== IDEA =============
    // in each iteration
    // each ant has to...
    // 1. find a solution and update its global best & iters_without_improvement if better  -  INDEPENDENT, WRITE (global best and iters_...), READ (PHEROMONES)
    // 2. wait for all other ants / at least neighbors to have done this                    -  needs some kind of barrier / vector with iteration number in it
    // 3. pull best solutions from neighbors                                                -  READ ACCESS TO OTHER PHEROMONES
    // 4. figure out best one and update pheromones                                         -  INDEPENDENT, WRITE (PHEROMONES)
    //
    // -> making this in a pipeline is hard because of the waiting for other ants...
    // -> solution could be to just take what we have & check that we at least have a solution (important for first iteration)
    // ==============================

    // initalize with 0.5 as usual with hyper cube framework
    // each ant has its own pheromones
    let pheromones = vec![UpperRowMatrix::<f64>::init(0.5, n); num_ants].into_iter()
        .map(|x| Arc::new(RwLock::new(x)))
        .collect::<Vec<_>>();

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(&problem, len_candidate_list);

    let best_solutions_improvement = vec![((usize::MAX, Vec::with_capacity(n)), 0usize); num_ants].into_iter()
        .map(|x| Arc::new(RwLock::new(x)))
        .collect::<Vec<_>>();

    let iteration_done = Arc::new(RwLock::new(vec![0usize;num_ants]));

    // PIPELINE SETUP
    let iterate_pipeline = pipeline!(
        parallel!(move |x: (usize, Arc<RwLock<Vec<usize>>>, (Arc<(UpperRowMatrix<usize>, Vec<Vec<usize>>)>, Arc<RwLock<UpperRowMatrix<f64>>>, Arc<RwLock<((usize, Vec<usize>), usize)>>))| {
            let (ant_idx, iter_done, (arc, pheromones, mutex)) = x;
            let (ref mut best_solutions, ref mut iters_without_improvement) = *mutex.write().unwrap();
            let p = pheromones.read().unwrap();
            let r = cellular_ssp_iterate_one_ant(
                &p,
                best_solutions,
                &arc.0,
                &arc.1,
                alpha,
                beta,
                iters_without_improvement
            );
            iter_done.write().unwrap()[ant_idx] += 1;
            r.err()
        }, nthreads as i32),
        collect!()
    );

    // ITERATE
    let arc_problem_candidates = Arc::new((problem, candidate_lists));
    let mut stop_iter = 0usize;

    for iteration in 0..num_iterations {
        stop_iter = iteration;
        // potential early stopping
        if let Some(k) = use_early_stopping {
            if best_solutions_improvement.iter().all(|m| m.read().unwrap().1 >= k) {
                // eprintln!("Early stopping in iteration {}", iteration);
                break;
            }
        }

        // parallel iterate
        for (ant_idx, (muts, pheromone)) in best_solutions_improvement.iter().zip(pheromones.iter()).enumerate() {
            if let Err(e) = iterate_pipeline.post((ant_idx, iteration_done.clone(), (arc_problem_candidates.clone(), pheromone.clone(), muts.clone()))) {
                return Err(format!("Error in iteration {} when posting to pipeline: {:?}", iteration, e));
            }
        }

        // check that all ants have finished the first iteration -> ensure that a best solution is present
        while iteration_done.read().unwrap().iter().any(|i| *i < if should_wait_for_all {iteration+1} else {1}) {}

        // eprint!("\r{}", iteration);

        // sequential finsih iteration
        cellular_ssp_finish_iteration(&pheromones, ant_grid_layout, &best_solutions_improvement, evaporation);
    }
    // eprint!("\r");

    if let Some(err) = iterate_pipeline.collect().into_iter().reduce(|a,_| a) {
        return Err(format!("An error occured in the pipeline: {}", err));
    }

    // eprintln!("{:?}", iteration_done.read().unwrap());

    // return global-best out of all ants
    if let Some(mutex) = best_solutions_improvement.into_iter()
        .reduce(|a,b| if a.read().unwrap().0.0 < b.read().unwrap().0.0 {a} else {b}) 
    {
        let guard = mutex.read().unwrap();
        Ok((stop_iter, (guard.0.1.clone(), guard.0.0)))
    } else {
        Err("No best solution could be found. This should never happen...".to_string())
    }

}

#[inline]
pub fn cellular_ssp_iterate_one_ant(
    pheromones: &UpperRowMatrix<f64>,
    best_solutions: &mut (usize, Vec<usize>),
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64,
    beta: f64,
    iters_without_improvement: &mut usize,
) -> Result<(), String> {
    let mut rng = thread_rng();
    let n = problem.dim();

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

    // check if found tour is better than global best of this ant
    let (best_cost, best) = best_solutions;
    if tour_cost < *best_cost {
        *best_cost = tour_cost;
        *best = tour;
        *iters_without_improvement = 0;
    } else {
        *iters_without_improvement += 1;
    }

    Ok(())
}

#[inline]
pub fn cellular_ssp_finish_iteration(
    pheromones: &Vec<Arc<RwLock<UpperRowMatrix<f64>>>>,
    ant_grid_layout: (usize, usize),
    best_solutions_improvement: &Vec<Arc<RwLock<((usize, Vec<usize>), usize)>>>,
    evaporation: f64,
) {
    for (ant, mutex) in pheromones.iter().enumerate() {
        // evaporate
        {
            mutex.write().unwrap().mult_scalar(evaporation);
        }
        // find best solution in neighborhood
        let (grid_rows, grid_cols) = ant_grid_layout;
        let best = get_von_neumann_neighborhood_in_toroidal_grid(ant / grid_cols, ant % grid_cols, grid_rows, grid_cols)
            .into_iter()
            .map(|i| best_solutions_improvement.get(i).unwrap())
            .reduce(|a,b| if a.read().unwrap().0.0 < b.read().unwrap().0.0 {a} else {b})
            .unwrap();  // there will always be 5 elements in the iterator...

        // cellular model always uses global best, but best one from every neighborhood
        {
            let mut p = mutex.write().unwrap();
            update_pheromones_on_tour_cellular(&best.read().unwrap().0.1, &mut p, evaporation);
        }
    }
}

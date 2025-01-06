use std::sync::{atomic::{self, AtomicBool}, Barrier, RwLock};

use rand::thread_rng;

use crate::{algorithms::sequential_mmas::mmas_init_candidate_lists, data_structures::upper_row_matrix::UpperRowMatrix};

use super::{cellular_aco, cellular_check_parameters, cellular_iterate, get_von_neumann_neighborhood_in_toroidal_grid, get_von_neumann_neighborhood_in_toroidal_grid_with_wrap_around, update_pheromones_on_tour_cellular};



/// performs cellular ant colony optimization using a von-neumann neighborhood, implemented with Rusts standard library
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
pub fn cellular_aco_std(
    nthreads: usize,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    if nthreads < 1 {return cellular_aco(num_iterations, problem, num_ants, alpha, beta, evaporation, len_candidate_list, use_early_stopping);}

    let ((rows,cols), (row_split, col_split)) = cellular_check_parameters(nthreads, evaporation, num_ants)?;

    let rows_per_thread = rows / row_split;
    let cols_per_thread = cols / col_split;

    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);
    let ref_candidates = &candidate_lists;

    let barrier = Barrier::new(nthreads);
    let ref_bar = &barrier;
    
    let cells_per_thread = rows_per_thread*cols_per_thread;
    // Vec<     each thread gets its own mini matrix
    //   RwLock<    locking the whole mini matrix of each thread
    //      Vec<        one best solution per cell in mini matrix
    //          (Vec<usize>, usize)     best solution (vector of city indices) and its cost
    // >>>
    let mut best_solutions: Vec<RwLock<Vec<(usize, Vec<usize>)>>> = Vec::with_capacity(nthreads);
    for _ in 0..nthreads {
        best_solutions.push(RwLock::new(vec![(usize::MAX, Vec::with_capacity(problem.dim()));cells_per_thread]));
    }
    let ref_solutions = &best_solutions;

    let should_stop = AtomicBool::new(true);
    let use_early_stopping = if let Some(k) = use_early_stopping {
        Some((k, &should_stop))
    } else {
        None
    };
 
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(nthreads);
        let mut i = 0usize;
        for _ in 0..row_split {
            for _ in 0..col_split {
                handles.push(scope.spawn(move || {
                    cellular_std_thread_main(
                        i,
                        rows, 
                        cols,
                        row_split,
                        col_split,
                        ref_bar,
                        ref_solutions,
                        num_iterations,
                        problem,
                        ref_candidates,
                        alpha,
                        beta,
                        evaporation,
                        use_early_stopping,
                    )
                }));
                i += 1;
            }
        }
        // join handles and get best solution
        if let Some(res) = handles.into_iter().filter_map(|h| match h.join() {
            Ok(r) => r.ok(),
            Err(_) => None,
        })
        .reduce(|a,b| if a.1.1 < b.1.1 {a} else {b}) {
            Ok(res)
        } else {
            Err("All threads produced errors.".to_string())
        }
    })
}

pub fn cellular_std_thread_main(
    thread_idx: usize,
    rows: usize,
    cols: usize,
    row_split: usize,
    col_split: usize,
    barrier: &Barrier,
    best_solutions: &Vec<RwLock<Vec<(usize, Vec<usize>)>>>,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    use_early_stopping: Option<(usize, &AtomicBool)>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    // idea: 
    // split best solutions into nthreads separate vectors 
    // 1. variant: using an RwLock -> during iteration only the thread will need write access (-> threads don't block each other)
    //                             -> during finish_iteration the threads only read (need only a reference) -> don't block each other
    //                             -> needs Barrier for synchronization
    // 2. variant: give each thread its corresponding one -> use message passing to send neighborhood best
    //                             -> problem is, that a channel clones objects -> need extra memory and maybe slower becaus eof memcpy

    // CHOOSE variant 1.

    let nthreads = row_split * col_split;
    if thread_idx >= nthreads {return Err(format!("The thread index ({}) is >= the number of threads ({})", thread_idx, nthreads));}

    let (rows_per_thread, cols_per_thread) = (rows / row_split, cols / col_split);
    let cells_per_thread = rows_per_thread * cols_per_thread;
    let (thread_row, thread_col) = (thread_idx / col_split, thread_idx % col_split);

    let mut rng = thread_rng();
    let n = problem.dim();

    let mut iters_without_improvement = vec![0usize; cells_per_thread];
    let mut pheromones = vec![UpperRowMatrix::<f64>::init(0.5, n); cells_per_thread];

    // figure out neighbor threads
    let thread_neighborhood = get_von_neumann_neighborhood_in_toroidal_grid(thread_row, thread_col, row_split, col_split);
    let mut stop_iter = 0usize;

    for iteration in 0..num_iterations {
        stop_iter = iteration;

        if let Some((k, should_stop)) = use_early_stopping {
            // current value && new should stop as one atomic operation
            should_stop.fetch_and(iters_without_improvement.iter().all(|m| *m >= k), atomic::Ordering::Relaxed);
            // wait for all threads to have done this
            barrier.wait();
            // check if stopping ok
            if should_stop.load(atomic::Ordering::Relaxed) {
                // eprintln!("{}: stopping in iteration {}", thread_idx, iteration);
                break
            } 
            // to ensure that all have loaded the value before the next iteration
            barrier.wait();
            // reset to true for next time (only one thread needs to do this)
            if thread_idx == 0 {
                should_stop.store(true, atomic::Ordering::Relaxed);
            }
        }

        // get write access to thread local best solutions -> no 2 threads will access this at the same time
        if let Ok(mut read_thread_best) = best_solutions[thread_idx].write() {
            cellular_iterate(&mut rng, &pheromones, read_thread_best.as_mut(), problem, candidate_lists, alpha, beta, &mut iters_without_improvement)?;
        } else {
            return Err("Error when reading the pheromone matrices guarded by RwLock".to_string());
        };

        // need to wait for all threads to have updated best solutions before exchange -> don't poison locks
        barrier.wait();
        // needed because otherwise one thread might be faster -> threads are in different iterations

        // exchange a.k.a. finsih iteration
        for (ant, p) in pheromones.iter_mut().enumerate() {
            // evaporate
            p.mult_scalar(evaporation);
    
            // find best solution in neighborhood
            let (idx,best_thread_neighborhood) = get_von_neumann_neighborhood_in_toroidal_grid_with_wrap_around(
                ant / cols_per_thread, 
                ant % cols_per_thread, 
                rows_per_thread, 
                cols_per_thread
            ).into_iter()
                // to get neighboring threads when we are on a boundary
                .zip(thread_neighborhood)
                // get read access to potentially neighboring threads
                .map(|((cell_idx,wrapped), neighboring_thread)| if wrapped {
                    (cell_idx, best_solutions[neighboring_thread].read().unwrap())
                } else {
                    (cell_idx, best_solutions[thread_idx].read().unwrap())
                })
                // reduce based on minimal cost
                .reduce(|(ai,a),(bi,b)| if a.get(ai).unwrap().0 < b.get(bi).unwrap().0 {(ai,a)} else {(bi,b)})
                .unwrap();  // there will always be 5 elements in the iterator...
    
            // cellular model always uses global best, but best one from every neighborhood
            // what really is returned is the matrix of the best thread and the index inside it
            let (_, nb) = &best_thread_neighborhood[idx];
            update_pheromones_on_tour_cellular(nb, p, evaporation);
        }

        // wait for all to have done this -> get deadlocks sometimes if not done
        barrier.wait();        
    }
    
    // find best solution inside 
    if let Some(thread_best) = best_solutions[thread_idx].read().unwrap().iter().reduce(|a,b| if a.0 < b.0 {a} else {b}) {
        Ok((stop_iter, (thread_best.1.clone(), thread_best.0)))
    } else {
        Err(format!("No ant in thread {} produced a solution.", thread_idx))
    }
}

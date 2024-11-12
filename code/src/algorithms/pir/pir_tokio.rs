use std::sync::Arc;

use crate::{data_structures::upper_row_matrix::UpperRowMatrix, get_schedule_from_idx, seq_mmas};



/// performs PIR on MMAS using tokio
/// 
/// **Formulas used for the pheromone range**:
/// - tmax = 1/(1-p) * 1/f(s^gb) is used (-> updates when new global best is found) where p is the evaporation factor (meaning during evaporation we calculate x *= evaporation)
/// - tmin = tmax (1-nthroot(p_best)) / ((n/2 - 1) (nthroot(p_best))) where for now p_best=0.05 instead of tmax/2n (correlates roughly to p_best=0.005) where n is the dimension (number of nodes) which is only used when local search is enabled which we don't support yet
/// 
/// dropped pheromone by best ant is 1/L where L is the tour length
/// 
/// no re-initialization
/// 
/// no local search (for now)
/// 
/// # Input
/// - _nthreads_: specify the number of threads that should be used (nthreads > 0), if nthreads <= 1 it is executed sequentially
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
/// callbacks are not available (for now)
/// 
/// # Result
/// - Ok(_): the global best found roundtrip as node indices 
/// - Err(_): if some errors occure 
/// 
/// # Recommended parameters (from paper)
/// 1. beta=2, alpha=1, m=n, evaporation=0.98 (0.9 also okay), schedule_use_only_iteration_best, p_best=0.05 (not quite tmin=tmax/2n), candidate lsits of length 20
/// 2. beta=2, alpha=1, m=25, evaporation=0.8, default_schedule, tmin=tmax/2n, candidate lsit of length 20, re-initialization when 50 iterations no improvements (not possible here)
/// 
/// # Recommended parameters (from my experiments)
/// - beta in range \[2,3\]
/// - alpha=1
/// - m=n or m=n/2 for larger instances
/// - evaporation=0.9
/// - candidate lists of length 10
/// - schedule: both are fine
pub fn pir_tokio_mmas(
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
) -> Result<(Vec<usize>, usize), String> {

    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let Ok(rt) = tokio::runtime::Builder::new_multi_thread().worker_threads(1).max_blocking_threads(nthreads).build() else {
        return Err("Error during creation of tokio runtime.".to_string());
    };

    rt.block_on(execute_async(nthreads, num_iterations, problem, num_ants, alpha, beta, schedule_idx, evaporation, len_candidate_list, use_early_stopping))

}

async fn execute_async(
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
) -> Result<(Vec<usize>, usize), String> {
    let problem = Arc::new(problem);

    let mut handles = vec![];
    for _ in 0..nthreads {
        let p = problem.clone();
        // spawn_blocking because it is a cpu bound task
        handles.push(tokio::task::spawn_blocking(move || {
                        seq_mmas(num_iterations, &p, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping)
                    }));
    }
    let mut res = vec![];
    for handle in handles {
        res.push(handle.await.ok());
    }
    if let Some(r) = res.into_iter().filter_map(|r| if let Some(r) = r {r.ok()} else {None}).reduce(|acc,e| if e.1 < acc.1 {e} else {acc}) {
        Ok(r)
    } else {
        Err("All threads failed. No result can be returned.".to_string())
    }

    // let problem = Arc::new(problem);
    // let vec = vec![problem.clone(); nthreads];

    // if let Some(res) = vec.into_iter()
    //     .map(|p| {
    //         tokio::task::spawn_blocking(move || {
    //             seq_mmas(num_iterations, &p, num_ants, alpha, beta, get_schedule_from_idx(schedule_idx), evaporation, len_candidate_list, None, use_early_stopping)
    //         })
    //     })
    //     .filter_map(|t| t.await.ok())
    //     .reduce(|acc,e| if e.1 < acc.1 {e} else {acc}) 
    // {
    //     Ok(res)
    // } else {
    //     Err("All threads failed. No result can be returned.".to_string())
    // }
}

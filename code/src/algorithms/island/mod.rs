pub mod island_std;
pub mod island_rayon;
pub mod island_ssp;
pub mod island_tokio;

use std::sync::{atomic::{self, AtomicBool}, mpsc::{Receiver, Sender}, Barrier};

use rand::thread_rng;

use crate::{
    data_structures::upper_row_matrix::UpperRowMatrix, 
    algorithms::sequential_mmas::{
        get_schedule_from_idx, 
        mmas_finish_iteration, 
        mmas_init_candidate_lists, 
        mmas_iterate, 
        nn_tour, 
        update_tmin_tmax
    }
};

pub fn island_main_per_thread(
    thread_idx: usize,
    comm_initial: usize,
    comm_frequency: usize,
    send_to_succ: Sender<(usize, Vec<usize>)>,
    recv_from_pred: Receiver<(usize, Vec<usize>)>,
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_idx: usize, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<(usize, &AtomicBool, &Barrier)>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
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
        if let Some((k, should_stop, bar)) = use_early_stopping {
            // current value && new should stop as one atomic operation
            should_stop.fetch_and(iters_without_improvement >= k, atomic::Ordering::Relaxed);
            // wait for all threads to have done this
            bar.wait();
            // check if stopping ok
            if should_stop.load(atomic::Ordering::Relaxed) {
                // eprintln!("{}: stopping in iteration {}", thread_idx, iteration);
                break
            } 
            // to ensure that all have loaded the value before the next iteration
            bar.wait();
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
                    iters_without_improvement = 0;
                },
                Err(e) => {return Err(format!("{}: Error when receiving from predecessor: {}", thread_idx, e.to_string()));}
            }
            // sync iterations - probably not necessary...
            // sync_iter_bar.wait();
        }
    }

    Ok((stop_iter, (global_best, global_best_cost)))
}
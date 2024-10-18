use std::usize;

use crate::data_structures::upper_row_matrix::UpperRowMatrix;


pub fn schedule_use_only_iteration_best(_: usize) -> bool {
    false
}

/// schedule taken from ["Max-Min Ant System" form Thoams Stützle and Holger H. Hoos (2000)](https://doi.org/10.1016/S0167-739X(00)00043-1)
/// 
/// frequency of taking global best
/// - first 25 never
/// - every 5 for 25 to 75
/// - every 3 for 75 to 125
/// - every 2 for 125 to 250
/// - every iteration for over 250
/// 
/// # Returns 
/// - false if iteration-best should be used and true if global-best should be used
pub fn default_schedule(iteration: usize) -> bool {
    if iteration < 25 {
        false
    } else if iteration < 75 {
        (iteration - 25) % 5 == 0
    } else if iteration < 125 {
        (iteration - 75) % 3 == 0
    } else if iteration < 250 {
        (iteration - 125) % 2 == 0
    } else {
        true
    }   
}

/// performs sequential MMAS
/// 
/// **Formulas used for the pheromone range**:
/// - tmax = 1/(1-p) * 1/f(s^gb) is used (-> updates when new global best is found) where p is the evaporation factor
/// - tmin = tmax/2n where n is the dimension (numbe rof nodes) instead of tmax (1-nthroot(p_best)) / ((n/2 - 1) (nthroot(p_best)))
/// (correlates roughly to p_best=0.005)
/// 
/// dropped pheromone by best ant is 1/L where L is the tour length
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
/// - _beta_: control influence of heuristic
/// - _schedule_: function for determining if iteration-best (returns false) or global-best (true) should be used given the current iteration
/// - _evaporation_: controls how much pheromone gets evaporated (=1 means no evaporation, =0 means all gets evaporated) -> needs to be in range \[0,1\]
/// - _len_candidate_list_: the length of the candidate list (closest neighbors per node that are considered during evaporation)
/// 
/// # Result
/// - the optimal/found roundtrip as node indices 
/// 
/// # Recommended parameters (from paper)
/// 1. beta=2, alpha=1, m=n, evaporation=0.98 (0.9 also okay), schedule_use_only_iteration_best, p_best=0.05 (not quite tmin=tmax/2n), candidate lsits of length 20
/// 2. beta=2, alpha=1, m=25, evaporation=0.8, default_schedule, tmin=tmax/2n, candidate lsit of length 20, re-initialization when 50 iterations no improvements (not possible here)
pub fn seq_mmas(
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f32, 
    beta: f32, 
    schedule_use_global: impl Fn(usize)->bool, 
    evaporation: f32,
    len_candidate_list: usize,
) -> Vec<usize> {

    // initalize with t_max
    // what to use bc we don't have a gloabl best yet?
    // -> tour length should be the maximum possible -> we can't find this easily
    // but, when tour length is big, 1/f(s^gb) is really close to zero
    // since we don't want t_max = t_min = 0, we choose a quite small value...
    // let's just use 1
    let pheromones = UpperRowMatrix::<f32>::init(1.0, problem.dim());

    // define the candidate lists
    
    // TODO

    // declare global best
    let mut global_best: Vec<usize> = vec![];
    global_best.reserve_exact(problem.dim());
    let mut global_best_cost = usize::MAX;

    // start the iterations
    for iteration in 0..num_iterations {

        // declare iteration best
        let mut iteration_best: Vec<usize> = vec![];
        iteration_best.reserve_exact(problem.dim());
        let mut iteration_best_cost = usize::MAX;

        // for each ant
        for _ in 0..num_ants {

            // place in random start node

            // wander around until all nodes visited (dim-times)
            // track travelled distance (tour length) and the tour
            let mut tour: Vec<usize> = vec![];
            tour.reserve_exact(problem.dim());

            for _ in 0..problem.dim() {

            }

            // check if found tour is better than iteration_best

        }

        // check if iteration-best is better than global-best and update if necessary
        // -> update t_min and t_max in this case

        // evaporate

        // update pheromone matrix based on schedule


    }

    // return global-best
    global_best

}
pub mod cellular_std;
pub mod cellular_rayon;
pub mod cellular_tokio;
pub mod cellular_ssp;


use rand::{rngs::ThreadRng, seq::SliceRandom, thread_rng, Rng};

use crate::data_structures::upper_row_matrix::UpperRowMatrix;

use super::sequential_mmas::{compute_total, mmas_init_candidate_lists};

/// # Description
/// - tries to find the as square as possible grid dimensions for the given number of ants
/// - intended for cellular aco
/// 
/// # Returns
/// - (rows, cols)
/// - cols >= rows
pub fn find_grid_dim(num_ants: usize) -> (usize, usize) {
    // special case num_ants=2 -> get_divisors returns [2] instead of [] as usual...
    if num_ants == 2 {
        return (1,2);
    }
    let divisors = divisors::get_divisors(num_ants);
    let len = divisors.len();
    let k = len / 2;
    if divisors.is_empty() {
        // prime number
        (1,num_ants)
    } else if len % 2 == 1 {
        // square number has uneven amount of divisors -> take middle
        (divisors[k], divisors[k])
    } else {
        // any other number -> len is even -> k = len/2 will be first value in second half of divisors -> k-1 is corresponding factor
        (divisors[k-1], divisors[k])
    }
}

/// # Description
/// - tries to split up a grid into n regions with the same number of cells
/// - it will first try to split up the longer side leading to not always optimal as-square-as-possible splits
/// 
/// # Parameters
/// - grid: side length of the grid in format (shorter,longer)
/// - n: number of regions it should be split into
/// 
/// # Returns
/// - Some((shorter_split, longer_split)) if splitting is possible
/// - None else
pub fn get_n_even_splits_of_grid(grid: (usize,usize), n: usize) -> Option<(usize,usize)> {
    // divide up longer side
    let longer_split = num_integer::gcd(grid.1, n);
    // divide up shorter side with remaining number of splits 'n/longer_split'
    let shorter_split = num_integer::gcd(grid.0, n/longer_split);
    // check if split possible
    if shorter_split*longer_split == n {Some((shorter_split, longer_split))} else {None}
}

pub fn update_pheromones_on_tour_cellular(tour: &Vec<usize>, pheromones: &mut UpperRowMatrix<f64>, evaporation: f64) {
    let evap = 1.0-evaporation;
    for i in 0..(tour.len()-1) {
        pheromones[[tour[i], tour[i+1]]] += evap/* * 1.0 */;
    }
    // update the last connection from last node to first node
    pheromones[[tour[tour.len()-1], tour[0]]] += evap;
}

/// # Returns
/// Ok(((grid_rows, grids_cols), (row_splits, col_splits)))
/// Err(e) if some parameter was in a not supported range, no grid could be found, or no split for the grid could be found 
pub fn cellular_check_parameters(nthreads: usize, evaporation: f64, num_ants: usize) -> Result<((usize, usize), (usize, usize)), String> {
    if evaporation < 0.0 || evaporation > 1.0 {return Err(format!("evaporation needs to be in range [0,1]! Got {}", evaporation));}

    let grid = find_grid_dim(num_ants); 
    // println!("{:?}", ant_grid_layout);
    // shorter side comes first
    if grid.0 < 3 {
        return Err(format!("The specified number of ants ({}) resulted in grid dimensions of {:?}, which is a not allowed format since one side is smaller than 3 (neighborhoods don't make sense in such small cases)", num_ants, grid));
    }

    let split = if nthreads < 2 {
        (1usize,1usize)
    } else {
        let Some(s) = get_n_even_splits_of_grid(grid, nthreads) else {
            return Err(format!("For the grid {:?} no split into {} equal regions could be found.", grid, nthreads));
        };
        s
    };

    Ok((grid, split))
}

/// performs cellular ant colony optimization using a von-neumann neighborhood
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
pub fn cellular_aco(
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    evaporation: f64,
    len_candidate_list: usize,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {
    let (ant_grid_layout, _) = cellular_check_parameters(1,evaporation, num_ants)?;

    let mut rng = thread_rng();

    let n = problem.dim();

    // initalize with 0.5 as usual with hyper cube framework
    // each ant has its own pheromones
    let mut pheromones = vec![UpperRowMatrix::<f64>::init(0.5, n); num_ants];

    let len_candidate_list = usize::min(len_candidate_list, n-1);
    let candidate_lists = mmas_init_candidate_lists(problem, len_candidate_list);

    // declare global best
    let mut best_solutions = vec![(usize::MAX, Vec::with_capacity(n)); num_ants];
    let mut iters_without_improvement = vec![0usize;num_ants];
    let mut stop_iter = 0usize;

    // start the iterations
    for iteration in 0..num_iterations {
        stop_iter = iteration;
        if let Some(k) = use_early_stopping {
            if iters_without_improvement.iter().all(|m| *m >= k) {
                eprintln!("Early stopping in iteration {}", iteration);
                break;
            }
        }

        cellular_iterate(&mut rng, &pheromones, &mut best_solutions, problem, &candidate_lists, alpha, beta, &mut iters_without_improvement)?;

        cellular_finish_iteration(&mut pheromones, ant_grid_layout, &best_solutions, evaporation);
    }

    // return global-best out of all ants
    if let Some((c,b)) = best_solutions.into_iter().reduce(|a,b| if a.0 < b.0 {a} else {b}) {
        Ok((stop_iter, (b, c)))
    } else {
        Err("No best solution could be found. This should never happen...".to_string())
    }

}


#[inline]
pub fn cellular_iterate(
    rng: &mut ThreadRng,
    pheromones: &Vec<UpperRowMatrix<f64>>,
    best_solutions: &mut Vec<(usize, Vec<usize>)>,
    problem: &UpperRowMatrix<usize>,
    candidate_lists: &Vec<Vec<usize>>,
    alpha: f64,
    beta: f64,
    iters_without_improvement: &mut Vec<usize>,
) -> Result<(), String> {
    let n = problem.dim();

    // for each ant
    for (ant, p) in pheromones.iter().enumerate() {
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

                    let new_prob = compute_total(p[[current_node, j]], problem[[current_node, j]], alpha, beta);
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
                        Some((*neighbor, compute_total(p[[current_node, *neighbor]], problem[[current_node, *neighbor]], alpha, beta)))
                    })
                    .collect::<Vec<(usize, f64)>>();
                // choose randomly
                let next_node = match probs.choose_weighted(rng, |(_, prob)| *prob) {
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
        let (best_cost, best) = best_solutions.get_mut(ant).unwrap();
        if tour_cost < *best_cost {
            *best_cost = tour_cost;
            *best = tour;
            iters_without_improvement[ant] = 0;
        } else {
            iters_without_improvement[ant] += 1;
        }

    }

    Ok(())
}

#[inline]
fn sub_one(row_or_col: usize, rows_or_cols: usize) -> (usize,bool) {
    if row_or_col > 0 {(row_or_col - 1, false)} else {(rows_or_cols - 1, true)}
}

#[inline]
fn add_one(row_or_col: usize, rows_or_cols: usize) -> (usize,bool) {
    if row_or_col < rows_or_cols - 1 {(row_or_col + 1, false)} else {(0, true)}
}

/// returns the von neumann neighborhood with cell indices of a cell in a torodial grid including the cell itself (the first element)
/// 
/// sequence: middle, left, bottom, right, top
/// 
/// # Example
/// ```rust
/// // normal case
/// let nh = get_von_neumann_neighborhood_in_torodial_grid(1,1,10,6);
/// assert_eq!(nh[0], 7);
/// assert_eq!(nh[1], 1);
/// assert_eq!(nh[2], 8);
/// assert_eq!(nh[3], 13);
/// assert_eq!(nh[4], 6);
/// // edge case
/// let nh = get_von_neumann_neighborhood_in_torodial_grid(2,0,10,6);
/// assert_eq!(nh[0], 12);
/// assert_eq!(nh[1], 6);
/// assert_eq!(nh[2], 13);
/// assert_eq!(nh[3], 18);
/// assert_eq!(nh[4], 17);
/// ```
pub fn get_von_neumann_neighborhood_in_toroidal_grid(
    row: usize,
    col: usize,
    rows: usize,
    cols:usize
) -> [usize; 5] {
    [
        get(row, col, cols),
        get(sub_one(row, rows).0, col, cols),
        get(row, add_one(col, cols).0, cols),
        get(add_one(row, rows).0, col, cols),
        get(row, sub_one(col, cols).0, cols),
    ]
}

pub fn get_von_neumann_neighborhood_in_toroidal_grid_with_wrap_around(
    row: usize,
    col: usize,
    rows: usize,
    cols:usize
) -> [(usize, bool); 5] {
    let rm1 = sub_one(row, rows);
    let cp1 = add_one(col, cols);
    let rp1 = add_one(row, rows);
    let cm1 = sub_one(col, cols);
    [
        (get(row, col, cols), false),
        (get(rm1.0, col, cols), rm1.1),
        (get(row, cp1.0, cols), cp1.1),
        (get(rp1.0, col, cols), rp1.1),
        (get(row, cm1.0, cols), cm1.1),
    ]
}

/// assumes that you give it a row in [0, rows) and a col in [0, cols)
#[inline]
fn get(
    row: usize,
    col: usize,
    cols:usize
) -> usize {
    row*cols + col
}

#[inline]
pub fn cellular_finish_iteration(
    pheromones: &mut Vec<UpperRowMatrix<f64>>,
    ant_grid_layout: (usize, usize),
    best_solutions: &Vec<(usize, Vec<usize>)>,
    evaporation: f64,
 ) {
    for (ant, p) in pheromones.iter_mut().enumerate() {
        // evaporate
        p.mult_scalar(evaporation);

        // find best solution in neighborhood
        let (grid_rows, grid_cols) = ant_grid_layout;
        let (_,neighborhood_best) = get_von_neumann_neighborhood_in_toroidal_grid(ant / grid_cols, ant % grid_cols, grid_rows, grid_cols).into_iter()
            .map(|i| best_solutions.get(i).unwrap())
            .reduce(|a,b| if a.0 < b.0 {a} else {b})
            .unwrap();  // there will always be 5 elements in the iterator...

        // cellular model always uses global best, but best one from every neighborhood
        update_pheromones_on_tour_cellular(neighborhood_best, p, evaporation);
    }
}
use std::sync::RwLock;

use crate::data_structures::upper_row_matrix::UpperRowMatrix;

use super::sequential_mmas::update_pheromones_on_tour;

pub mod cgms_std;
pub mod cgms_rayon;
pub mod cgms_ssp;


pub fn cgms_update_tmin_tmax(n: usize, cost: usize, evaporation: f64, tmin: &mut f64, tmax: &mut f64) {
    *tmax = 1.0 / ((1.0 - evaporation) * cost as f64);
    *tmin = *tmax / (2*n) as f64;
}

#[inline]
pub fn cgms_finish_iteration(
    n: usize,
    pheromones: &RwLock<UpperRowMatrix<f64>>,
    global_best: &RwLock<Vec<usize>>,
    global_best_cost: &RwLock<usize>,
    best: &mut Vec<usize>,
    best_cost: &mut usize,
    iteration_best: Vec<usize>,
    iteration_best_cost: usize,
    iteration: usize,
    evaporation: f64,
    schedule_use_global: &impl Fn(usize)->bool,
    tmin: &RwLock<f64>,
    tmax: &RwLock<f64>,
    iters_without_improvement: &RwLock<usize>,
) {
    // evaporate
    pheromones.write().unwrap().mult_scalar(evaporation);

    // update pheromone matrix based on schedule
    if schedule_use_global(iteration) && ! best.is_empty() {
        update_pheromones_on_tour(best, *best_cost, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    } else {
        update_pheromones_on_tour(&iteration_best, iteration_best_cost, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    }

    // update thread_best
    if iteration_best_cost < *best_cost {
        *best = iteration_best;
        *best_cost = iteration_best_cost;
    } 

    // update global_best
    if *best_cost < *global_best_cost.read().unwrap() {
        *global_best.write().unwrap() = best.clone();
        *global_best_cost.write().unwrap() = *best_cost;

        cgms_update_tmin_tmax(n, *best_cost, evaporation, &mut tmin.write().unwrap(), &mut tmax.write().unwrap());

        // found new best -> reset counter
        *iters_without_improvement.write().unwrap() = 0;
    } else {
        *iters_without_improvement.write().unwrap() += 1;
    }
}

#[inline]
pub fn cgms_finish_iteration_with_guard(
    n: usize,
    pheromones: &RwLock<UpperRowMatrix<f64>>,
    global_best: &RwLock<Vec<usize>>,
    global_best_cost: &RwLock<usize>,
    lock_best: &RwLock<(usize, Vec<usize>)>,
    iteration_best: Vec<usize>,
    iteration_best_cost: usize,
    iteration: usize,
    evaporation: f64,
    schedule_use_global: &impl Fn(usize)->bool,
    tmin: &RwLock<f64>,
    tmax: &RwLock<f64>,
    iters_without_improvement: &RwLock<usize>,
) {
    // evaporate
    pheromones.write().unwrap().mult_scalar(evaporation);

    // update pheromone matrix based on schedule
    if schedule_use_global(iteration) && ! lock_best.read().unwrap().1.is_empty() {
        update_pheromones_on_tour(&lock_best.read().unwrap().1, lock_best.read().unwrap().0, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    } else {
        update_pheromones_on_tour(&iteration_best, iteration_best_cost, &mut pheromones.write().unwrap(), &tmin.read().unwrap(), &tmax.read().unwrap());
    }

    // update thread_best
    if iteration_best_cost < lock_best.read().unwrap().0 {
        lock_best.write().unwrap().1 = iteration_best;
        lock_best.write().unwrap().0 = iteration_best_cost;
    } 

    // update global_best
    if lock_best.read().unwrap().0 < *global_best_cost.read().unwrap() {
        *global_best.write().unwrap() = lock_best.read().unwrap().1.clone();
        *global_best_cost.write().unwrap() = lock_best.read().unwrap().0;

        cgms_update_tmin_tmax(n, lock_best.read().unwrap().0, evaporation, &mut tmin.write().unwrap(), &mut tmax.write().unwrap());

        // found new best -> reset counter
        *iters_without_improvement.write().unwrap() = 0;
    } else {
        *iters_without_improvement.write().unwrap() += 1;
    }
}

for (ant, p) in pheromones.iter_mut().enumerate() {
    p.mult_scalar(evaporation);
    // find best solution in neighborhood
    let (rows, cols) = ant_grid_layout;
    let (_,neighborhood_best) = get_von_neumann_neighborhood_in_toroidal_grid(
        ant / cols, ant % cols, rows, cols
    ).into_iter().map(|i| best_solutions.get(i).unwrap())
        .reduce(|a,b| if a.0 < b.0 {a} else {b}).unwrap();  

    update_pheromones(neighborhood_best, p, evaporation);
}

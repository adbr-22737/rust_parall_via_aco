ant_colony_optimization(instance,parameters):
    initialize_pheromone_trails()
    while not stop_condition():
        construct_solutions()
        apply_local_search() #optional
        update_trails()
    return global_best_tour

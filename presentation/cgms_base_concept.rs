for thread in threads { for iteration in 0..niters {
    /* construct solutions */            barrier.wait();
    /* update shared pheromone matrix */ barrier.wait(); } }

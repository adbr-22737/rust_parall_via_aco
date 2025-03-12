for thread in threads { for iteration in 0..niters {
// OR
for i in 0..(nthreads * niters) {
    let colony_idx = i % nthreads;
    
// loop-body
    /* construct solutions */            barrier.wait();
    /* update shared pheromone matrix */ barrier.wait();

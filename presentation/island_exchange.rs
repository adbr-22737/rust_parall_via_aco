if iteration > comm_initial && iteration % comm_frequency == 0 {
	if let Err(e) = send_to_succ.send((global_best_cost, global_best.clone())) {return Err(/*...*/);}
	match recv_from_pred.recv() {
		Ok((c,t)) => if c < global_best_cost {
			global_best_cost = c;
			global_best = t;
			iters_without_improvement = 0;},
		Err(e) => {return Err(/*...*/);} } 
}

let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
	.worker_threads(1).max_blocking_threads(nthreads)
	.build() else {return Err(...);};
let problem = Arc::new(problem);
rt.block_on(async { let mut handles = vec![];
	for _ in 0..nthreads {
		let p = problem.clone();
		handles.push(tokio::task::spawn_blocking(
			move || seq_mmas(&p, /*params*/))); }
	let mut res = vec![];
	for handle in handles {if let Ok(r) = handle.await {res.push(r)}}
	/*...*/ // find optimal tour
})

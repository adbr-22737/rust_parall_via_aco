let res = thread::scope(|scope| {
	let mut handles = vec![];
	for _ in 0..nthreads {
		handles.push(scope.spawn(|| seq_mmas(problem, /*params*/)));
	}
	handles.into_iter().filter_map(|handle| {
		match handle.join() {
			Ok(res) => res.ok(),
			Err(_) => None, // filter out & use others
		}}) 
	.reduce(|a,b| if b.1 < a.1 {b} else {a})
});
if let Some(r) = res {Ok(r)} else {Err(/*...*/)}

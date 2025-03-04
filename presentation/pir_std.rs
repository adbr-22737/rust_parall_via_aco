let problem = Arc::new(problem);
let mut handles = vec![];
for _ in 0..(nthreads-1) {
	let problem = problem.clone();
	handles.push(
		thread::spawn(move || seq_mmas(&problem, /*params*/)));
} // executing the n-th colony on the master
let main_res = seq_mmas(&problem, /*params*/);
let res = handles.into_iter().filter_map(|handle| {
	match handle.join() {Ok(res) => res.ok(), Err(_) => None}}) 
.reduce(|a,b| if b.1 < a.1 {b} else {a}); // minimum cost
/*...*/ // finding better one between res and main_res

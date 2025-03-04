let problems = (0..nthreads).map(|_| problem);
let (mut senders, mut receivers) = (Vec::with_capacity(nthreads), Vec::with_capacity(nthreads));
let zero_sender = (0..nthreads).into_iter().filter_map(|i| {
	let (t,r) = mpsc::channel::<(usize, Vec<usize>)>();
	receivers.push(r);
	// because senders need to be shifted relative to recv
	if i == 0 {Some(t)} else { senders.push(t); None }
}).reduce(|a,_| a).unwrap();
senders.push(zero_sender);
let res: Vec<_> = zip(problems, zip(senders, receivers)).collect();

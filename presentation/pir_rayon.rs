let res = vec![problem; nthreads].into_par_iter()
	.filter_map(|p| seq_mmas(p, /*params*/).ok())
	.reduce(|| (vec![],usize::MAX), |a,b| if b.1 < a.1 {b} else {a});
// check if all colonies failed
if res.1 == usize::MAX {Err(...)} else {Ok(res)}

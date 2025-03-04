let problem = Arc::new(problem);
let pipeline = pipeline!(
	parallel!(move |p: Arc<UpperRowMatrix<usize>>| seq_mmas(&p, /*params*/).ok(), nthreads as i32),
	collect!() );
for _ in 0..nthreads {
	pipeline.post(problem.clone()).unwrap();}
if let Some(r) = pipeline.collect().into_iter()
	.reduce(|a,b| if b.1 < a.1 {b} else {a}) {Ok(r)} 
else {Err(/*...*/)}

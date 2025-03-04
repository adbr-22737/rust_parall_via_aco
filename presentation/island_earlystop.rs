// use_early_stopping: Option<(usize, &AtomicBool, &Barrier)>,
if let Some((k, should_stop, bar)) = use_early_stopping {
	should_stop.fetch_and(iters_without_improvement >= k, atomic::Ordering::Relaxed);
	bar.wait();
	if should_stop.load(atomic::Ordering::Relaxed) {break;} 
	bar.wait();
	if thread_idx == 0 {
		should_stop.store(true, atomic::Ordering::Relaxed);}
}

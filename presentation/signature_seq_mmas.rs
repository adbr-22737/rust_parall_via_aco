pub fn seq_mmas(
    num_iterations: usize,
    problem: &UpperRowMatrix<usize>, 
    num_ants: usize,
    alpha: f64, 
    beta: f64, 
    schedule_use_global: impl Fn(usize)->bool, 
    evaporation: f64,
    len_candidate_list: usize,
    mut use_callback: Option<&mut Vec<(f64, f64, usize, usize)>>,
    use_early_stopping: Option<usize>,
) -> Result<(usize, (Vec<usize>, usize)), String> {/*...*/}

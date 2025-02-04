// standard
use core::panic;
use std::{env, time::SystemTime};

// other crates
use tsplib::Instance;

// this crate
use rust_parall_via_aco::{
    algorithms::{
        cellular::{cellular_rayon::cellular_aco_rayon, cellular_ssp::{cellular_aco_ssp_all_in_pipeline, cellular_aco_ssp_only_construction, cellular_aco_ssp_splitup}, cellular_std::cellular_aco_std, cellular_tokio::cellular_aco_tokio/*, find_grid_dim, get_n_even_splits_of_grid, get_von_neumann_neighborhood_in_toroidal_grid*/}, cgms::{cgms_rayon::{cgms_rayon_flattened_mmas, cgms_rayon_simple_mmas}, cgms_ssp::cgms_ssp_mmas, cgms_std::cgms_std_mmas}, island::{island_rayon::island_rayon_mmas_ring, island_ssp::island_ssp_mmas_ring, island_std::island_std_mmas_ring, island_tokio::{island_tokio_mmas_ring, island_tokio_std_mmas_ring}}, pir::{
            pir_rayon::pir_rayon_mmas, 
            pir_ssp::pir_ssp_mmas, 
            pir_std::{pir_std_mmas, pir_std_mmas_scoped}, 
            pir_tokio::pir_tokio_mmas
        }, sequential_mmas::*
    }, default_parameters::*, tsplib_test::tsplib_matrix_converter::matrix_from_tsplib_instance
};


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.iter().any(|x| x == "-h" || x == "-?" || x == "--help") {
        print_help();
    } 
    else if args.iter().any(|x| x == "-t" || x == "--test") {
        test_main();
    }
    else {
        let mut param_par: Option<(String, String, usize)> = None;
        let mut param_comm_island: (usize, usize) = (DEF_COMM_INI, DEF_COMM_FREQ);

        let mut iterations = DEF_ITER;
        let mut alpha = DEF_ALPHA;
        let mut beta = DEF_BETA;
        let mut num_ants = DEF_ANTS;
        let mut schedule_idx = DEF_SCHEDULE;
        let mut evaporation = DEF_EVAP;
        let mut num_candidates = DEF_CANDIDATES;
        let mut use_callback = DEF_CALLBACK;
        let mut use_early_stopping = DEF_EARLYSTOP;

        let mut i = 1usize;
        while i < args.len() {
            if ! args[i].starts_with("-") {
                // assume it's the instance name & start_seq_mmas
                let schedule = get_schedule_from_idx(schedule_idx);

                let mut times = vec![];

                times.push(SystemTime::now());
                let instance = match tsplib::read(&args[i]) {
                    Ok(i) => i,
                    Err(e) => panic!("Error while reading the TSPLIB instance: {}", e),
                };

                times.push(SystemTime::now());
                let problem = match matrix_from_tsplib_instance(&instance) {
                    Ok(p) => p,
                    Err(e) => panic!("Error while converting the instance '{}' to an UpperRowMatrix: {}", instance.name, e),
                };

                let mut v = vec![];
                let callback = if use_callback {Some(&mut v)} else {None};
                let early_stop = if use_early_stopping == 0 {None} else {Some(use_early_stopping)};
                let nants = if num_ants == 0 {problem.dim()} else {num_ants};

                // execute parallel or sequential algorithms based on params
                if let Some((algo, lib, nthreads)) = param_par {
                    let (stop_iter, (tour, cost)) = match (algo.as_str(), lib.as_str()) {
                        ("pir", "std") => {
                            times.push(SystemTime::now());
                            let r = match pir_std_mmas(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing pir_std_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("pir", "scoped") => {
                            times.push(SystemTime::now());
                            let r = match pir_std_mmas_scoped(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing pir_std_mmas_scoped: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("pir", "ssp") => {
                            times.push(SystemTime::now());
                            let r = match pir_ssp_mmas(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing pir_ssp_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("pir", "rayon") => {
                            times.push(SystemTime::now());
                            let r = match pir_rayon_mmas(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing pir_rayon_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("pir", "tokio") => {
                            times.push(SystemTime::now());
                            let r = match pir_tokio_mmas(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing pir_tokio_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("island", "std") => {
                            times.push(SystemTime::now());
                            let r = match island_std_mmas_ring(
                                nthreads,
                                param_comm_island,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing island_std_mmas_ring: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("island", "rayon") => {
                            times.push(SystemTime::now());
                            let r = match island_rayon_mmas_ring(
                                nthreads,
                                param_comm_island,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing island_rayon_mmas_ring: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("island", "ssp") => {
                            times.push(SystemTime::now());
                            let r = match island_ssp_mmas_ring(
                                nthreads,
                                param_comm_island,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing island_ssp_mmas_ring: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("island", "tokio") => {
                            times.push(SystemTime::now());
                            let r = match island_tokio_mmas_ring(
                                nthreads,
                                param_comm_island,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing island_tokio_mmas_ring: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("island", "tokio-std") => {
                            times.push(SystemTime::now());
                            let r = match island_tokio_std_mmas_ring(
                                nthreads,
                                param_comm_island,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing island_tokio_mmas_ring: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "std") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_std(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_std: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "rayon") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_rayon(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_rayon: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "tokio") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_tokio(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_tokio: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "ssp-unchecked") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_ssp_all_in_pipeline(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_ssp: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "ssp-unchecked-simple") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_ssp_only_construction(
                                false,
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_ssp: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "ssp-checked") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_ssp_only_construction(
                                true,
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_ssp: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cellular", "ssp-split") => {
                            times.push(SystemTime::now());
                            let r = match cellular_aco_ssp_splitup(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cellular_aco_ssp_splitup: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cgms", "std") => {
                            times.push(SystemTime::now());
                            let r = match cgms_std_mmas(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cgms_std_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cgms", "rayon-simple") => {
                            times.push(SystemTime::now());
                            let r = match cgms_rayon_simple_mmas(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cgms_rayon_simple_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cgms", "rayon-flattened") => {
                            times.push(SystemTime::now());
                            let r = match cgms_rayon_flattened_mmas(
                                nthreads,
                                iterations,
                                &problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cgms_rayon_flattened_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        ("cgms", "ssp") => {
                            times.push(SystemTime::now());
                            let r = match cgms_ssp_mmas(
                                nthreads,
                                iterations,
                                problem,
                                nants,
                                alpha,
                                beta,
                                schedule_idx,
                                evaporation,
                                num_candidates,
                                early_stop
                            ) {
                                Ok(r) => r,
                                Err(e) => panic!("Error while executing cgms_ssp_mmas: {}", e),
                            };
                            times.push(SystemTime::now());
                            r
                        },
                        _ => panic!("Not supported combination of algorithm and library. Got algo = '{}' and lib = '{}'", algo, lib)
                    };

                    // print results and stats
                    // callbacks are currently not available for parallel algorithms
                    print_results_and_stats(nthreads, iterations, stop_iter, use_early_stopping, alpha, beta, nants, schedule_idx, evaporation, num_candidates, &instance, &tour, cost, &times, None);

                } else {
                    // execute seq_mmas
                    times.push(SystemTime::now());

                    let (stop_iter, (tour, cost)) = match seq_mmas(
                        iterations, 
                        &problem, 
                        nants, 
                        alpha, 
                        beta, 
                        schedule, 
                        evaporation, 
                        num_candidates, 
                        callback, 
                        early_stop
                    ) {
                        Ok(r) => r,
                        Err(e) => panic!("Error while executing seq_mmas: {}", e),
                    };

                    times.push(SystemTime::now());
                    
                    // print results and stats
                    print_results_and_stats(0, iterations, stop_iter, use_early_stopping, alpha, beta, nants, schedule_idx, evaporation, num_candidates, &instance, &tour, cost, &times, if use_callback {Some(&v)} else {None});
                }
                
                // finish program
                return;

            } else {
                // PARAMETERS
                // -  -p <a> <c> <n>, --parallel=<a>_<c>_<n>  if this option is used, the algorithm will be executed in parallel, otherwise mmas will be executed sequentially
                //                                            - <a> describes the algorithm to use, available: 'pir', later: 'island', 'cgms' (coarse-grain master-slave), 'cellular'
                //                                            - <c> describes the library to use, available: 'std' (Rust standard library), 'ssp' (rust-ssp), later: 'rayon', 'tokio'
                //                                            note: not all combinations of <a> and <c> might be valid
                //                                            - <n> gives the number of threads to use, if n=0, all available threads are used
                // -  -f <i> <f>, --comm=<i>_<f>              if the parallel algorithm specified is 'island', this option does something, otherwise it does not affect anything
                //                                            - <i> describes the initial number of iterations without communciation between the colonies (default: {DEF_COMM_INI})
                //                                            - <f> describes the frequency of communication (every f iterations) (default: {DEF_COMM_FREQ})
                // -  -i <n>, --iterations=<n>                specify the number of iterations (default: {DEF_ITER})
                // -  -a <x>, --alpha=<x>                     specify the influence of pheromone (default: {DEF_ALPHA})
                // -  -b <x>, --beta=<x>                      specify the influence of the heuristic (default: {DEF_BETA})
                // -  -n <n>, --ants=<n>                      specify the number of ants that should be used (default: {DEF_ANTS})
                //                 note: if n=0 the number of ants will be equal to the number of nodes in the instance, else n ants are used
                // -  -s <n>, --schedule=<n>                  specify index of which schedule to execute (default: {DEF_SCHEDULE})
                //                 options: {SCHEDULE_DEFAULT} for default_schedule, {SCHEDULE_ONLY_ITERBEST} for schedule_use_only_iteration_best
                // -  -e <x>, --evaporation=<x>               specify the evaporation (needs to be in range [0,1]) (default: {DEF_EVAP})
                // -  -l <n>, --candidates=<n>                specify the length of the candidate_list (default: {DEF_CANDIDATES})
                // -  -c <b>, --callback=<b>                  specify if callback should be used (default: {DEF_CALLBACK})
                // -  -q <n>, --earlystop=<n>                 specify if early stopping should be used (default: {DEF_EARLYSTOP})
                //                 note: if n=0 no early stopping is used, if n>0 it is stopped early after n iterations without improvement"
                let matched = match args[i].as_str() {
                    "-p" => {
                        param_par = if SUPPORTED_PAR_ALGORITHMS.contains(&args[i+1].as_str()) 
                                && SUPPORTED_PAR_LIBRARIES.contains(&args[i+2].as_str())
                        {
                            let nthreads: usize = match args[i+3].parse() {
                                Ok(n) => n,
                                Err(e) => panic!("Couldn't parse third argument after '-p' as usize: {}", e),
                            };
                            Some((args[i+1].clone(), args[i+2].clone(), nthreads))
                        } else {
                            panic!(
"The given algorithm or library is not supported for parallelization.
Supported algorithms are {:?}. Got: {}
Supported libraries are {:?}. Got: {}", SUPPORTED_PAR_ALGORITHMS, args[i+1], SUPPORTED_PAR_LIBRARIES, args[i+2]);
                        };
                        i += 2; // we have 2 more extra parameters as usual
                        true
                    },
                    "-f" => {
                        param_comm_island.0 = match args[i+1].parse() {
                            Ok(ini) => ini,
                            Err(e) => panic!("Couldn't parse first argument after '-f' as usize: {}", e),
                        };
                        param_comm_island.1 = match args[i+2].parse() {
                            Ok(freq) => freq,
                            Err(e) => panic!("Couldn't parse second argument after '-f' as usize: {}", e),
                        };
                        i += 1; // 1 more extra parameter as usual
                        true
                    },
                    "-i" => {
                        iterations = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&iterations) ,e),
                        };
                        true
                    },
                    "-a" => {
                        alpha = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-a' as {}: {}",get_type_name_of(&alpha) ,e),
                        };
                        true
                    },
                    "-b" => {
                        beta = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-b' as {}: {}",get_type_name_of(&beta) ,e),
                        };
                        true
                    },
                    "-n" => {
                        num_ants = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&num_ants) ,e),
                        };
                        true
                    },
                    "-s" => {
                        schedule_idx = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&schedule_idx) ,e),
                        };
                        true
                    },
                    "-e" => {
                        evaporation = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&evaporation) ,e),
                        };
                        true
                    },
                    "-l" => {
                        num_candidates = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&num_candidates) ,e),
                        };
                        true
                    },
                    "-c" => {
                        use_callback = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&evaporation) ,e),
                        };
                        true
                    },
                    "-q" => {
                        use_early_stopping = match args[i+1].parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&use_early_stopping) ,e),
                        };
                        true
                    },
                    _ => false,
                };
                if matched {
                    i += 1; // increment because we needed args[i+1]
                } else {
                    if args[i].starts_with("--parallel=") {
                        let param_str = args[i].replace("--parallel=", "");
                        let params: Vec<&str> = param_str.split("_").collect();
                        if params.len() != 3 {
                            panic!("3 parameters are expected in the format for option --parallel=<a>_<c>_<n>. You gave '{}' as parameters.", param_str);
                        }
                        param_par = if SUPPORTED_PAR_ALGORITHMS.contains(&params[0]) 
                                && SUPPORTED_PAR_LIBRARIES.contains(&params[1])
                        {
                            let nthreads: usize = match params[2].parse() {
                                Ok(n) => n,
                                Err(e) => panic!("Couldn't parse third argument after '--parallel=<a>_<c>_<n>' as usize: {}", e),
                            };
                            Some((params[0].to_string(), params[1].to_string(), nthreads))
                        } else {
                            panic!(
"The given algorithm or library is not supported for parallelization.
Supported algorithms are {:?}. Got: {}
Supported libraries are {:?}. Got: {}", SUPPORTED_PAR_ALGORITHMS, args[i+1], SUPPORTED_PAR_LIBRARIES, args[i+2]);
                        };
                    } else if args[i].starts_with("--comm=") {
                        let p_str = args[i].replace("--comm=", "");
                        let ps: Vec<&str> = p_str.split("_").collect();
                        if ps.len() != 2 {
                            panic!("2 parameters are expected in the format for option --comm=<i>_<f>. You gave '{}' as parameters.", p_str);
                        }
                        param_comm_island.0 = match ps[0].parse() {
                            Ok(ini) => ini,
                            Err(e) => panic!("Couldn't parse argument <i> in '--comm=<i>_<f>' as usize: {}", e),
                        };
                        param_comm_island.1 = match ps[1].parse() {
                            Ok(freq) => freq,
                            Err(e) => panic!("Couldn't parse argument <f> in '--comm=<i>_<f>' as usize: {}", e),
                        };
                    } else if args[i].starts_with("--iterations=") {
                        iterations = match args[i].replace("--iterations=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&iterations) ,e),
                        };
                    } else if args[i].starts_with("--alpha=") {
                        alpha = match args[i].replace("--alpha=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&alpha) ,e),
                        };
                    } else if args[i].starts_with("--beta=") {
                        beta = match args[i].replace("--beta=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&beta) ,e),
                        };
                    } else if args[i].starts_with("--ants=") {
                        num_ants = match args[i].replace("--ants=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&num_ants) ,e),
                        };
                    } else if args[i].starts_with("--schedule=") {
                        schedule_idx = match args[i].replace("--schedule=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&schedule_idx) ,e),
                        };
                    } else if args[i].starts_with("--evaporation=") {
                        evaporation = match args[i].replace("--evaporation=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&evaporation) ,e),
                        };
                    } else if args[i].starts_with("--candidates=") {
                        num_candidates = match args[i].replace("--candidates=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&num_candidates) ,e),
                        };
                    } else if args[i].starts_with("--callback=") {
                        use_callback = match args[i].replace("--callback=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&use_callback) ,e),
                        };
                    } else if args[i].starts_with("--earlystop=") {
                        use_early_stopping = match args[i].replace("--earlystop=", "").parse(){
                            Ok(i) => i,
                            Err(e) => panic!("Couldn't parse argument after '-i' as {}: {}",get_type_name_of(&use_early_stopping) ,e),
                        };
                    } else {
                        panic!("No expected option matched {}. argument: {}", i, args[i]);
                    }
                }
            }
            i += 1;
        }
        // only reachable if no name was given for a tsp instance
        eprintln!("You haven't given a path to a TSPLIB instance that should be loaded!
        ");
        print_help();
    }
}

fn print_help() {
    eprintln!(
"usage of 'rust_parall_via_aco <-h | -? | --help | -t | --test | [options] <name>>'

    -  <name>                                  the path to the tsplib instance that you want to load
    -  -h, -?, --help                          display this help page   (other options get ignored)
    -  -t, --test                              execute test_main        (other options get ignored)
    -  -p <a> <c> <n>, --parallel=<a>_<c>_<n>  if this option is used, the algorithm will be executed in parallel, otherwise mmas will be executed sequentially
                                               - <a> describes the algorithm to use, available: 'pir', 'island', 'cgms' (coarse-grain master-slave), 'cellular'
                                               - <c> describes the library to use, available: 'std', 'scoped' (only for pir), 'rayon', 'ssp', 'ssp-split', 'ssp-(un)checked(-simple)' (only for cellular), 'tokio', 'tokio-std' (only for island)
                                               note: not all combinations of <a> and <c> might be valid
                                               - <n> gives the number of threads to use, if n=0, all available threads are used
    -  -f <i> <f>, --comm=<i>_<f>              if the parallel algorithm specified is 'island', this option does something, otherwise it does not affect anything
                                               - <i> describes the initial number of iterations without communciation between the colonies (default: {DEF_COMM_INI})
                                               - <f> describes the frequency of communication (every f iterations) (default: {DEF_COMM_FREQ})
    -  -i <n>, --iterations=<n>                specify the number of iterations (default: {DEF_ITER})
    -  -a <x>, --alpha=<x>                     specify the influence of pheromone (default: {DEF_ALPHA})
    -  -b <x>, --beta=<x>                      specify the influence of the heuristic (default: {DEF_BETA})
    -  -n <n>, --ants=<n>                      specify the number of ants that should be used (default: {DEF_ANTS})
                                               note: if n=0 the number of ants will be equal to the number of nodes in the instance, else n ants are used
    -  -s <n>, --schedule=<n>                  specify index of which schedule to execute (default: {DEF_SCHEDULE})
                                               options: {SCHEDULE_DEFAULT} for default_schedule, {SCHEDULE_ONLY_ITERBEST} for schedule_use_only_iteration_best
    -  -e <x>, --evaporation=<x>               specify the evaporation (needs to be in range [0,1]) (default: {DEF_EVAP})
    -  -l <n>, --candidates=<n>                specify the length of the candidate_list (default: {DEF_CANDIDATES})
    -  -c <b>, --callback=<b>                  specify if callback should be used (default: {DEF_CALLBACK})
    -  -q <n>, --earlystop=<n>                 specify if early stopping should be used (default: {DEF_EARLYSTOP})
                                               note: if n=0 no early stopping is used, if n>0 it is stopped early after n iterations without improvement"
    );
}

fn test_main() { 
    // let mut arr = vec![0,1,2];
    // {
    //     let borrow1 = &mut arr;
    //     borrow1[0] += 1;
    //     let borrow2 = &mut arr;
    //     borrow2[1] += 1;
    //     println!("{:?}", borrow1);
    //     println!("{:?}", borrow2);
    // }
    // println!("{:?}", arr);

    // let arr = vec![0,1,2];
	// {
	// 	// valid underlying value -> valid reference
	// 	let borrow = &arr;
	// 	println!("{:?}", borrow);
	// }
	// {
	// 	// 'arr' moved in this scope
    //     let moved = arr;
	// 	println!("{:?}", moved);
	// 	// 'arr' and 'moved' are dropped here (scope ends) 
	// }
	// // !!! another borrow/access of 'arr' is prevented !!!
	// println!("{:?}", &arr); // ERROR: "value borrowed here after move"

    // eprintln!("Size of usize: {}", size_of::<usize>());

    // // WOKRING: using scopes or drop(...) to unlock the mutex
    // let x = std::sync::Mutex::new(5);
    // println!("{x:?}"); // x.data = 5
    // {
    //     let mut g = x.lock().unwrap();
    //     *g = 4;
    // }
    // println!("{x:?}"); // x.data = 4
    // {
    //     let mut h = x.lock().unwrap();
    //     *h = 3;
    // }
    // println!("{x:?}"); // x.data = 3
    // // DEADLOCK EXAMPLE: 2nd x.lock() blocks until mutex is free
    // let x = std::sync::Mutex::new(5);
    // let mut g = x.lock().unwrap();
    // let mut h = x.lock().unwrap(); // deadlock here
    // println!("{x:?}");
    // *g = 4;
    // println!("{x:?}");
    // *h = 3;
    // println!("{x:?}");

    // for n in [1,2,4,6,10,16,20,24,25,60,120] {
    //     let grid = find_grid_dim(n);
    //     println!("{}: grid={:?}", n, grid);
    //     for t in [1,2,3,4,5,6,8,16,24] {
    //         let split = get_n_even_splits_of_grid(grid, t);
    //         println!("{}, t={}: split={:?}", n, t, split);
    //     }
    // }

    // let n = 17usize;
    // let v = divisors::get_divisors(n);
    // assert_eq!(v, vec![]);
    // let n = 60usize;
    // let v = divisors::get_divisors(n);
    // assert_eq!(v, vec![2,3,4,5,6,10,12,15,20,30]);
    // let n = 49usize;
    // let v = divisors::get_divisors(n);
    // assert_eq!(v, vec![7]);
    // let n = 2usize;
    // let v = divisors::get_divisors(n);
    // assert_eq!(v, vec![2]);
    // eprintln!("PASSED");

    // // normal case
    // let nh = get_von_neumann_neighborhood_in_torodial_grid(1,1,10,6);
    // assert_eq!(nh[0], 7);
    // assert_eq!(nh[1], 1);
    // assert_eq!(nh[2], 8);
    // assert_eq!(nh[3], 13);
    // assert_eq!(nh[4], 6);
    // // edge case
    // let nh = get_von_neumann_neighborhood_in_torodial_grid(2,0,10,6);
    // assert_eq!(nh[0], 12);
    // assert_eq!(nh[1], 6);
    // assert_eq!(nh[2], 13);
    // assert_eq!(nh[3], 18);
    // assert_eq!(nh[4], 17);

    // tsplib_test1();
    // tsplib_converter_test1();
    // tsplib_all_valid_instances();

    // let mut x = 2.0;
    // check_bounds(&mut x, &1.0, &1.5);
    // println!("{}", x);

    // test_seq_mmas();
    // test_seq_mmas_on_paper_instances_tab5();
    // test_eil51_extreme_iterations();
    // test_seq_mmas_callback();

    // let p_x = f64::exp(f64::ln(0.05 / 100 as f64));
    // println!("{}", p_x);
    // let mut tmin = (1.0 - p_x) / (p_x * ((20 + 1)/2) as f64);
    // println!("{}", tmin);
    // let tmax = 1.0 / (0.8 * 30000 as f64);
    // println!("{}", tmax);
    // tmin *= tmax;
    // println!("{}", tmin);

    // test_seq_mmas_early_stopping();

    println!("ALL TESTS PASSED!");
}

fn get_type_name_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn print_results_and_stats(
    nthreads: usize,
    max_iterations: usize, 
    stop_iter: usize, 
    early_stopping: usize, 
    alpha: f64, 
    beta: f64, 
    num_ants: usize, 
    schedule_idx: usize, 
    evaporation: f64, 
    num_candidates: usize, 
    instance: &Instance,
    best_tour: &Vec<usize>,
    best_cost: usize,
    times: &Vec<SystemTime>,
    callback_stats: Option<&Vec<(f64, f64, usize, usize)>>,
) {
    println!(
"PARAMETERS:
name,value
nthreads,{nthreads}
max_iter,{max_iterations}
stop_iter,{stop_iter}
early_stop,{early_stopping}
alpha,{alpha}
beta,{beta}
num_ants,{num_ants}
schedule_idx,{schedule_idx}
evaporation,{evaporation}
num_candidates,{num_candidates}

INFO:
name,value
instance,{}
comment,{}
tour,\"{best_tour:?}\"
cost,{best_cost}

STATS:
name,value,unit
read,{},µs
convert,{},µs
seq_mmas,{},µs

CALLBACK:", instance.name, instance.comment.join(" "), 
    times[1].duration_since(times[0]).unwrap().as_micros(), times[2].duration_since(times[1]).unwrap().as_micros(),
    times[3].duration_since(times[2]).unwrap().as_micros()
);
    if let Some(v) = callback_stats {
        println!("iteration,tmin,tmax,global_best,iter_best");
        for (i,(tmin,tmax,global_best,iter_best)) in v.iter().enumerate() {
            println!("{},{},{},{},{}", i,*tmin,*tmax,*global_best,*iter_best);
        }
    } else {
        println!("None");
    }
    
}

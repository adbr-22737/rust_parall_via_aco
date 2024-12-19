use std::time::SystemTime;

use crate::{algorithms::sequential_mmas::{default_schedule, schedule_use_only_iteration_best, seq_mmas}, tsplib_test::tsplib_matrix_converter::matrix_from_tsplib_instance};



pub fn test_seq_mmas() {
    println!("test_seq_mmas");
    println!("=============");
    println!("");
    let t1 = SystemTime::now();
    let instance = tsplib::read("../../TSPLIB/supported_tsp/ulysses16.tsp").expect("Error while loading ulysses16");
    let t2 = SystemTime::now();
    println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());
    let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
    let t3 = SystemTime::now();
    println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());
    let (_,(tour, cost)) = seq_mmas(10000, &problem, 16, 2.0, 1.0, default_schedule, 0.9, 10, None, None).expect("Error during seq_mmas");
    let t4 = SystemTime::now();
    println!("Seq. MMAS:            {} µs", t4.duration_since(t3).unwrap().as_micros());
    println!("");
    println!("Tour:      {:?} ({})", tour.into_iter().map(|x| x+1).collect::<Vec<usize>>(), cost);
    println!("Should be: {:?} ({})", vec![1,14,13,12,7,6,15,5,11,9,10,16,3,2,4,8], 6859)
}

/// with paper params (seq_mmas(100000, &problem, instance.dimension, 1.0, 2.0, schedule_use_only_iteration_best, 0.98, 20)):
/// - Loading instance:     19 µs
/// - Converting to matrix: 11 µs
/// - Seq. MMAS:            130302991 µs, 100000 iterations
/// - cost:   964    vs. best from paper:   428
/// 
/// with personal params (seq_mmas(1000, &problem, instance.dimension, 2.0, 1.0, schedule_use_only_iteration_best, 0.8, 10)):
/// - Loading instance:     20 µs
/// - Converting to matrix: 10 µs
/// - Seq. MMAS:            741514 µs, 1000 iterations
/// - cost:   474    vs. best from paper:   428
pub fn test_eil51_extreme_iterations() {
    println!("test_eil51_extreme_iterations");
    println!("=============================");
    println!("");

    let t1 = SystemTime::now();
    let instance = tsplib::read("../../TSPLIB/supported_tsp/eil51.tsp").expect("Error while loading eil51");
    let t2 = SystemTime::now();
    println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());

    let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
    let t3 = SystemTime::now();
    println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());

    // actually used parameters in paper: alpha=1, beta=2, rho=0.98, candidate_list=20, only iteration_best, iterations of probably up to 100000
    // > here I used some that work way better
    // alpha should be almost always higher than beta, evaporation needs to be lower (> higher exploitation meaning earlier convergence)
    // smaller candidate lsits seem to do way better
    let Ok((_,(_, cost))) = seq_mmas(1000, &problem, instance.dimension, 2.0, 1.0, schedule_use_only_iteration_best, 0.8, 10, None, None) else {
        println!("FAILED");
        return;
    };
    let t4 = SystemTime::now();
    println!("Seq. MMAS:            {} µs, {} iterations", t4.duration_since(t3).unwrap().as_micros(), 1000);
    println!("cost:   {}    vs. best from paper:   428", cost);
}

pub fn test_seq_mmas_on_paper_instances_tab5() {
    println!("test_seq_mmas_on_paper_instances_tab5");
    println!("=====================================");

    let instances = [
        ("eil51",   428,   750),
        ("kroA100", 21337, 1000),
        ("d198",    15953, 1100),
        ("lin318",  42347, 1200),
    ];

    for (name, best, iterations) in instances {
        println!("");
        println!("{}", name);
        println!("");

        let t1 = SystemTime::now();
        let instance = tsplib::read(format!("../../TSPLIB/MMAS_problems_tab5/{}.tsp", name)).expect(format!("Error while loading {}", name).as_str());
        let t2 = SystemTime::now();
        println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());

        let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
        let t3 = SystemTime::now();
        println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());

        // actually used parameters in paper: alpha=1, beta=2, rho=0.98, candidate_list=20, only iteration_best, iterations of probably up to 100000
        // > here I used some that work way better
        // alpha should be almost always higher than beta, evaporation needs to be lower (> higher exploitation meaning earlier convergence)
        // smaller candidate lsits seem to do way better
        let (_,(tour, cost)) = match seq_mmas(
            iterations, 
            &problem, 
            instance.dimension, 
            1.0, 
            2.0, 
            schedule_use_only_iteration_best, 
            0.98, 
            20, 
            None,
            Some(100)
        ) {
            Ok(res) => res,
            Err(e) => {
                println!("FAILED: {}", e);
                continue;
            }
        };
        let t4 = SystemTime::now();
        println!("Seq. MMAS:            {} µs, {} iterations", t4.duration_since(t3).unwrap().as_micros(), iterations);
        println!("cost:   {}    vs. best from paper:   {}", cost, best);
        println!("tour:   {}, {:?}", tour.len(), tour);
        println!("");
    }
}

pub fn test_seq_mmas_on_paper_instances_tab7() {
    println!("test_seq_mmas_on_paper_instances_tab7");
    println!("=====================================");

    let instances = [
        ("d198", 15780, 107),
        ("lin318", 42029, 78),
        ("pcb442", 50778, 450),
        ("att532", 27686, 290),
        ("rat783", 8806, 806),
        ("pcb1173", 56892, 1139),
        ("d1291", 50801, 670),
        ("fl1577", 22261, 1410),
    ];

    for (name, best, iterations) in instances {
        println!("");
        println!("{}", name);
        println!("");

        let t1 = SystemTime::now();
        let instance = tsplib::read(format!("../../TSPLIB/MMAS_problems_tab7/{}.tsp", name)).expect(format!("Error while loading {}", name).as_str());
        let t2 = SystemTime::now();
        println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());

        let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
        let t3 = SystemTime::now();
        println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());

        let Ok((_,(_, cost))) = seq_mmas(iterations, &problem, 25, 1.0, 2.0, default_schedule, 0.8, 20, None, None) else {
            println!("FAILED");
            continue;
        };
        let t4 = SystemTime::now();
        println!("Seq. MMAS:            {} µs, {} iterations", t4.duration_since(t3).unwrap().as_micros(), iterations);
        println!("cost:   {}    vs. best from paper:   {}", cost, best);
        println!("");
    }
}

pub fn test_seq_mmas_callback() {
    println!("test_seq_mmas_callback");
    println!("======================");
    println!("");
    let t1 = SystemTime::now();
    let instance = tsplib::read("../../TSPLIB/supported_tsp/ulysses16.tsp").expect("Error while loading ulysses16");
    let t2 = SystemTime::now();
    println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());
    let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
    let t3 = SystemTime::now();
    println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());
    let mut data = vec![];
    let (_, _) = seq_mmas(1000, &problem, 16, 2.0, 1.0, default_schedule, 0.8, 16, Some(&mut data), None).expect("Error during seq_mmas");
    let t4 = SystemTime::now();
    println!("Seq. MMAS:            {} µs", t4.duration_since(t3).unwrap().as_micros());
    println!("");
    println!("iter,tmin,tmax,global_best_cost,iteration_best_cost");
    for (i, (tmin, tmax, cost, i_cost)) in data.into_iter().enumerate() {
        println!("{},{},{},{},{}", i, tmin, tmax, cost, i_cost);
    }
}

pub fn test_seq_mmas_early_stopping() {
    println!("test_seq_mmas_early_stopping");
    println!("============================");
    println!("");
    let t1 = SystemTime::now();
    let instance = tsplib::read("../../TSPLIB/supported_tsp/ulysses16.tsp").expect("Error while loading ulysses16");
    let t2 = SystemTime::now();
    println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());
    let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
    let t3 = SystemTime::now();
    println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());
    let mut data = vec![];
    let early = 100usize;
    let (_,(_, cost)) = seq_mmas(1000, &problem, 16, 1.0, 2.0, default_schedule, 0.98, 16, Some(&mut data), Some(early)).expect("Error during seq_mmas");
    let t4 = SystemTime::now();
    println!("Seq. MMAS:            {} µs, found {}, optimal {}", t4.duration_since(t3).unwrap().as_micros(), cost, 6859);
    println!("  using early stopping after {} iterations without global best improvement", early);
    println!("");
    println!("iter,tmin,tmax,global_best_cost,iteration_best_cost");
    for (i, (tmin, tmax, cost, i_cost)) in data.into_iter().enumerate() {
        println!("{},{},{},{},{}", i, tmin, tmax, cost, i_cost);
    }
}
use std::time::SystemTime;

use crate::{algorithms::sequential_mmas::{default_schedule, schedule_use_only_iteration_best, seq_mmas}, tsplib_test::tsplib_matrix_converter::matrix_from_tsplib_instance};



pub fn test_seq_mmas() {
    println!("test_seq_mmas");
    println!("=============");
    println!("");
    let t1 = SystemTime::now();
    let instance = tsplib::read("../TSPLIB/supported_tsp/ulysses16.tsp").expect("Error while loading ulysses16");
    let t2 = SystemTime::now();
    println!("Loading instance:     {} µs", t2.duration_since(t1).unwrap().as_micros());
    let problem = matrix_from_tsplib_instance(&instance).expect("Error while converting instance to matrix");
    let t3 = SystemTime::now();
    println!("Converting to matrix: {} µs", t3.duration_since(t2).unwrap().as_micros());
    let (tour, cost) = seq_mmas(10000, &problem, 16, 2.0, 1.0, default_schedule, 0.9, 16).expect("Error during seq_mmas");
    let t4 = SystemTime::now();
    println!("Seq. MMAS:            {} µs", t4.duration_since(t3).unwrap().as_micros());
    println!("");
    println!("Tour:      {:?} ({})", tour.into_iter().map(|x| x+1).collect::<Vec<usize>>(), cost);
    println!("Should be: {:?} ({})", vec![1,14,13,12,7,6,15,5,11,9,10,16,3,2,4,8], 6859)
}
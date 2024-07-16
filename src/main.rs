pub mod data_structures;
pub mod algorithms;

use std::time::Instant;

use data_structures::basic_directed_weighted_graph::BasicDirectedWeightedGraph;
use data_structures::sparse_csr::SparseCSR;


fn main() {
    basic_test();
    test_build_from_dense();
    test_row_access();
    test_random_basic_graph();
    time_random_basic_graph();
}

fn basic_test() {
    println!("BASIC TEST:");
    println!("-----------");

    let mut m = SparseCSR::<f32>::new(10, 5);

    println!("{:?}", m);

    m.set(1, 1, 1.0).unwrap();

    if let Err(e) = m.set(6, 9, 1.0) {
        println!("Got expected error {:?}", e);
    } else {
        println!("ERROR: Unexpected behaviour for setting (6,9) in matrix with (5,10): Got a value");
    }

    m.set(3, 7, 2.0).unwrap();

    println!("{:?}", m);

    m[[3,7]] = 3.0;

    println!("After m[[3,7]] = 3.0;");
    println!("{:?}", m);

    if let Err(e) = m.get(2,1) {
        println!("Got expected error {:?}", e);
    } else {
        println!("ERROR: Unexpected behaviour for getting (2,1) in matrix with (1,1) and (3,7) set: Got a value");
    }

    println!("===========");
    println!("");
}

fn test_build_from_dense() {
    println!("TEST BUILD FROM DENSE:");
    println!("----------------------");

    let dense = [
        1, 0, 0, 2,
        3, 4, 0, 0,
        0, 0, 0, 0,
        0, 0, 5, 0,
        0, 6, 7, 8
    ];

    let csr = SparseCSR::build_from_dense_matrix(dense, 4, 5);
    
    println!("{:?}", csr);

    println!("======================");
    println!("");
}

fn test_row_access() {
    println!("TEST ROW ACCESS:");
    println!("----------------");

    let dense = [
        1, 0, 0, 2,
        3, 4, 0, 0,
        0, 0, 0, 0,
        0, 0, 5, 0,
        0, 6, 7, 8
    ];

    let mut csr = SparseCSR::build_from_dense_matrix(dense, 4, 5);
    
    println!("{:?}", csr);

    println!("row 1: {:?}", csr.row(1));

    let (_col, val) = csr.row_mut(1).unwrap();
    val[1] += 1;

    println!("After row_mut: {:?}", csr);

    match csr.row(2) {
        Ok(v) => println!("ERROR: Got unexpected value in row 2: {:?}", v),
        Err(e) => println!("Got expected error {:?}", e),
    } 

    println!("================");
    println!("");
}

fn test_random_basic_graph() {
    println!("TEST RANDOM BASIC GRAPH:");
    println!("------------------------");

    let weight_interval = (1.0, 10.0);

    for a in (0..=10).into_iter().map(|x| x as f32 / 10.0) {
        let g = BasicDirectedWeightedGraph::build_with_random_connections(vec![0;5], weight_interval, a).unwrap();

        println!("{:?}: {:?}", a, g);
    }
    
    println!("========================");
    println!("");
}

fn time_random_basic_graph() {
    println!("TIME RANDOM BASIC GRAPH:");
    println!("------------------------");

    let weight_interval = (1.0, 10.0);

    let amount = 0.5;

    for n in [10, 100, 1000, 10000] {
        let start = Instant::now();
        let g = BasicDirectedWeightedGraph::build_with_random_connections(vec![0;n], weight_interval, amount).unwrap();
        println!("N={}\t\t{} µs", n, start.elapsed().as_micros());
    }
    
    println!("========================");
    println!("");
}


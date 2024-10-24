pub mod data_structures;
pub mod algorithms;
pub mod tsplib_test;

use std::time::Instant;

use algorithms::{dijkstra::dijkstra, seq_mmas_test::{test_eil51_extreme_iterations, test_seq_mmas, test_seq_mmas_callback, test_seq_mmas_on_paper_instances_tab5, test_seq_mmas_on_paper_instances_tab7}, sequential_mmas::check_bounds};
use data_structures::basic_directed_weighted_graph::BasicDirectedWeightedGraph;
use data_structures::sparse_csr::SparseCSR;
use tsplib_test::tsplib_test::{tsplib_all_valid_instances, tsplib_converter_test1, tsplib_test1};


fn main() {
    // tsplib_test1();
    // tsplib_converter_test1();
    // tsplib_all_valid_instances();

    // let mut x = 2.0;
    // check_bounds(&mut x, &1.0, &1.5);
    // println!("{}", x);

    // test_seq_mmas();
    test_seq_mmas_on_paper_instances_tab5();
    // test_eil51_extreme_iterations();
    // test_seq_mmas_callback();

    // let p_x = f32::exp(f32::ln(0.05 / 100 as f32));
    // println!("{}", p_x);
    // let mut tmin = (1.0 - p_x) / (p_x * ((20 + 1)/2) as f32);
    // println!("{}", tmin);
    // let tmax = 1.0 / (0.8 * 30000 as f32);
    // println!("{}", tmax);
    // tmin *= tmax;
    // println!("{}", tmin);

    // basic_test();
    // test_build_from_dense();
    // test_row_access();
    // test_random_basic_graph();
    // time_random_basic_graph();
    // test_dijkstra();
    // test_dijkstra_random_graph();
    // test_basic_graph_digraph();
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

    for n in [10, 100, 1000/* , 10000*/] {
        let start = Instant::now();
        let _g = BasicDirectedWeightedGraph::build_with_random_connections(vec![0;n], weight_interval, amount).unwrap();
        println!("N={}\t\t{} µs", n, start.elapsed().as_micros());
    }
    
    println!("========================");
    println!("");
}

fn test_dijkstra() {
    println!("TEST DIJKSTRA:");
    println!("------------------------");

    //   4
    //  / 
    // 2 --3
    // | / |
    // 0 - 1

    let mut graph = BasicDirectedWeightedGraph::new(vec![0;5]);
    let connections = [
        0., 1.5, 1., 3., 0.,
        1.5, 0., 0., 1.5, 0.,
        1., 0., 0., 2., 1.,
        3., 1.5, 2., 0., 0.,
        0., 0., 1., 0., 0.
    ];
    graph.edges = SparseCSR::build_from_dense_matrix(connections, 5, 5);

    if let Some(p) = dijkstra(&graph, 0, 4) {
        assert!(p.path == [0,2,4], "Wrong path from node 0 to 4");
        println!("{:?}", p.path);
    } else { 
        eprintln!("No graph found, but should find one"); 
    };
    
    if let Some(p) = dijkstra(&graph, 1, 4) {
        assert!(p.path == [1,0,2,4], "Wrong path from node 1 to 4");
        println!("{:?}", p.path);
    } else { 
        eprintln!("No graph found, but should find one"); 
    };

    if let Some(p) = dijkstra(&graph, 2, 3) {
        assert!(p.path == [2,3], "Wrong path from node 2 to 3");
        println!("{:?}", p.path);
    } else { 
        eprintln!("No graph found, but should find one"); 
    };
    
    println!("========================");
    println!("");
}

fn test_dijkstra_random_graph() {
    println!("TEST DIJKSTRA RANDOM GRAPH:");
    println!("------------------------");

    let graph = BasicDirectedWeightedGraph::build_with_random_connections(vec![0;6], (1.0, 3.0), 0.7).unwrap();
    println!("Edges = {:?}", graph.edges);

    let p = dijkstra(&graph, 0, 5);
    println!("Path (0->5) = {:?}", p);
    
    println!("========================");
    println!("");
}

fn test_basic_graph_digraph() {
    println!("TEST BASIC GRAPH DIGRAPH:");
    println!("------------------------");

    let graph = BasicDirectedWeightedGraph::build_with_random_connections((0..10).collect::<Vec<usize>>(), (1.0, 3.0), 0.3).unwrap();
    println!("{}", graph.print_digraph());
    
    println!("========================");
    println!("");
}


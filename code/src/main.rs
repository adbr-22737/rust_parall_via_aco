pub mod data_structures;
pub mod algorithms;
pub mod tsplib_test;

use algorithms::{seq_mmas_test::*, sequential_mmas::check_bounds};
use tsplib_test::tsplib_test::*;


fn main() {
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

    test_seq_mmas_early_stopping();
}

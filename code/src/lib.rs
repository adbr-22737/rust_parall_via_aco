pub mod data_structures;
pub mod algorithms;
pub mod tsplib_test;

pub mod default_parameters {
    pub const SUPPORTED_PAR_ALGORITHMS: [&str;4] = ["pir", "island", "cellular", "cgms"];
    pub const SUPPORTED_PAR_LIBRARIES: [&str; 12] = ["std", "scoped", "ssp", "ssp-split", "ssp-unchecked", "ssp-unchecked-simple", "ssp-checked", "rayon", "rayon-simple", "rayon-flattened", "tokio", "tokio-std"];

    pub const DEF_ITER: usize = 1000;
    pub const DEF_ALPHA: f64 = 1.0;
    pub const DEF_BETA: f64 = 2.0;
    pub const DEF_ANTS: usize = 0;
    pub const DEF_SCHEDULE: usize = 0;
    pub const DEF_EVAP: f64 = 0.9;
    pub const DEF_CANDIDATES: usize = 10;
    pub const DEF_CALLBACK: bool = false;
    pub const DEF_EARLYSTOP: usize = 0;

    // === FOR ISLAND ===
    /// another proposal was n/2 where n is the instance size
    pub const DEF_COMM_INI: usize = 100;
    /// another proposal was n/4 where n is the instance size  
    /// or every 25 iterations  
    /// I found 50 to be well suited across different instances
    pub const DEF_COMM_FREQ: usize = 50;
}
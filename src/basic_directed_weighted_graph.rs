use crate::sparse_csr::SparseCSR;
use rand::{self, Rng};

pub enum BasicDirectedWeightedGraphError {
    BadParameter(String),
}

/// N is the Node type
pub struct BasicDirectedWeightedGraph<N> {
    pub nodes: Vec<N>,
    pub edges: SparseCSR<f32>,
}

impl<N> BasicDirectedWeightedGraph<N> {
    pub fn new<I>(nodes: I) -> Self 
    where 
        I: IntoIterator<Item = N>
    {
        let n: Vec<N> = nodes.into_iter().collect();
        let num_nodes = n.len();
        Self {
            nodes: n,
            edges: SparseCSR::new(num_nodes, num_nodes),
        }
    }

    /// - resets current connections and generates arbitrary new ones
    /// - samples weights from _**weight_interval**_
    /// - _**amount_of_connections**_ is a value in the interval \[0,1\] that specifies how many connections each node has on average
    pub fn create_random_connections<I>(&mut self, weight_interval: (f32, f32), amount_of_connections: f32) -> Result<(), BasicDirectedWeightedGraphError>
    where 
        I: IntoIterator<Item = N> 
    {
        if amount_of_connections < 0.0 || amount_of_connections > 1.0 {
            return Err(BasicDirectedWeightedGraphError::BadParameter("amount_of_connections has to be in the interval [0,1]".to_string()));
        }

        let (low, high) = weight_interval;

        // self.edges.reset();

        let ids = Vec::from_iter(0..self.nodes.len());
        let mut rng = rand::thread_rng();
        let mut triplets: Vec<(usize, usize, f32)> = vec![];

        // build a vec of triplets -> SparseCSR matrix can be build from that
        for from in ids.iter() {
            for to in ids.iter() {
                if *from == *to {
                    continue;
                }
                if rng.gen::<f32>() < amount_of_connections {
                    triplets.push((*from, *to, rng.gen_range(low..high)));
                }
            }
        }

        let (w,h) = self.edges.dimensions();
        self.edges = SparseCSR::build_from_row_col_val_triplets(triplets, w, h);


        Ok(())
    }
}
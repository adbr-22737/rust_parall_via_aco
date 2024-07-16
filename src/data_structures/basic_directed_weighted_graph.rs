use std::fmt::Debug;

use super::sparse_csr::SparseCSR;
use rand::{self, Rng};

#[derive(Debug, Clone)]
pub enum BasicDirectedWeightedGraphError {
    BadParameter(String),
}

/// N is the Node type
#[derive(Debug, Clone)]
pub struct BasicDirectedWeightedGraph<N> 
where N: Debug
{
    pub nodes: Vec<N>,
    pub edges: SparseCSR<f32>,
}

impl<N> BasicDirectedWeightedGraph<N> 
where N: Debug
{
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

    /// see [Self::new] and [Self::create_random_connections]
    pub fn build_with_random_connections<I>(nodes: I, weight_interval: (f32, f32), amount_of_connections: f32) -> Result<Self, BasicDirectedWeightedGraphError> 
    where 
        I: IntoIterator<Item = N>
    {
        let mut g = BasicDirectedWeightedGraph::new(nodes);
        if let Err(e) = g.create_random_connections(weight_interval, amount_of_connections) {
            Err(e)
        } else {
            Ok(g)
        }
    }

    /// - resets current connections and generates arbitrary new ones
    /// - samples weights from _**weight_interval**_
    /// - _**amount_of_connections**_ is a value in the interval \[0,1\] that specifies how many connections each node has on average
    /// - creates no self connections
    pub fn create_random_connections(&mut self, weight_interval: (f32, f32), amount_of_connections: f32) -> Result<(), BasicDirectedWeightedGraphError>
    {
        if amount_of_connections < 0.0 || amount_of_connections > 1.0 {
            return Err(BasicDirectedWeightedGraphError::BadParameter("amount_of_connections has to be in the interval [0,1]".to_string()));
        }

        let (low, high) = weight_interval;

        // self.edges.reset();

        let len = self.nodes.len();
        let ids = Vec::from_iter(0..len);
        let mut rng = rand::thread_rng();
        let mut triplets: Vec<(usize, usize, f32)> = vec![];

        // build a vec of triplets -> SparseCSR matrix can be build from that
        for from in ids.iter() {
            for to in ids.iter() {
                // no self connections
                if *from == *to {
                    continue;
                }
                if rng.gen::<f32>() < amount_of_connections {
                    triplets.push((*from, *to, rng.gen_range(low..high)));
                }
            }
        }

        self.edges = SparseCSR::build_from_row_col_val_triplets(triplets, len, len);


        Ok(())
    }

    /// prints a digraph that can be copied to for example [viz-js](https://viz-js.com/)
    pub fn print_digraph(&self) -> String {
        let mut str = "digraph {\n".to_string();
        for (i, name) in self.nodes.iter().enumerate() {
            str = str + &format!("\t{} [label={:?}]\n", i, name);
        }
        for i in 0..self.nodes.len() {
            let Ok((col_indices, vals)) = self.edges.row(i) else {continue;};
            for (colidx, val) in col_indices.iter().zip(vals) {
                str = str + &format!("\t{} -> {} [label=\"{}\"]\n", i, *colidx, *val);
            }
        }
        str = str + "}";
        str
    }
}
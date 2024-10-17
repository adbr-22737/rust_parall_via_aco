use tsplib::*;

use crate::data_structures::upper_row_matrix::UpperRowMatrix;

pub fn euc2d(a: (f32, f32), b: (f32, f32)) -> usize {
    f32::sqrt((a.0 - b.0).powf(2.0) + (a.1 - b.1).powf(2.0)) as usize
}

pub fn max2d(a: (f32, f32), b: (f32, f32)) -> usize {
    f32::max((a.0 - b.0).abs(), (a.1 - b.1).abs()) as usize
}

pub fn man2d(a: (f32, f32), b: (f32, f32)) -> usize {
    ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as usize
}

pub fn ceil2d(a: (f32, f32), b: (f32, f32)) -> usize {
    euc2d(a, b) + 1
}

pub fn att(a: (f32, f32), b: (f32, f32)) -> usize {
    let xd = a.0 - b.0;
    let yd = a.1 - b.1;
    let rij = f32::sqrt( (xd*xd + yd*yd) / 10.0 );
    let tij = rij.trunc();
    if tij<rij {tij as usize + 1} else {tij as usize}
}

/// assumes you give it a valid instance
pub fn matrix_from_tsplib_instance(instance: Instance) -> Result<UpperRowMatrix<usize>, &'static str>
{
    let Some(t) = instance.type_ else {return Err("There was no Type given!");};
    if t != Type::Tsp {
        return Err("Only TSP is supported!");
    }

    let dim = instance.dimension;
    let Some(edge_weight_type) = instance.edge_weight_type else {return Err("There should be an edge weight type specified!");};
    let matrix = if edge_weight_type == EdgeWeightType::Explicit {
        let Some(edge_weight) = instance.edge_weight else {return Err("The edge weight type was Explicit, so an edge weight should be specified!");};
        match edge_weight {
            EdgeWeight::FullMatrix(vec) => todo!(),
            EdgeWeight::UpperRow(vec) => UpperRowMatrix::<usize>::new(vec, dim),
            EdgeWeight::LowerRow(vec) => todo!(),
            EdgeWeight::UpperDiagRow(vec) => todo!(),
            EdgeWeight::LowerDiagRow(vec) => todo!(),
            EdgeWeight::UpperCol(vec) => todo!(),
            EdgeWeight::LowerCol(vec) => todo!(),
            EdgeWeight::UpperDiagCol(vec) => todo!(),
            EdgeWeight::LowerDiagCol(vec) => todo!(),
            _ => {return Err("Not supported Edge Weight!");},
        }
    } else {
        let func = match edge_weight_type {
            EdgeWeightType::Euc2d => euc2d,
            EdgeWeightType::Max2d => max2d,
            EdgeWeightType::Man2d => man2d,
            EdgeWeightType::Ceil2d => ceil2d,
            _ => {return Err("Only Euc2d, Max2d, Man2d and Ceil2d are supported as Functions for calculating the distances!");}
        };
        // use the node coords and the function to calculate distances
        let Some(node_coord) = instance.node_coord else {return Err("A function was specified, but no node coords where given!");};
        let NodeCoord::Two(twos) = node_coord else {return Err("Only 2D Node Coords are supported");};

        let mut m = UpperRowMatrix::<usize>::init(0, dim);
        // symmetric TSP -> only upper half needed, but lower can be 
        // last row not necessary bc of symmetry
        for i in 0..(dim-1) {
            for j in (i+1)..dim {
                let (i1, x1, y1) = twos[i];
                let (i2, x2, y2) = twos[j];
                // using the node indices in the matrix instead of the vector position, but subtract one bc node indices are 1-based
                m[[i1-1,i2-1]] = func((x1,y1), (x2,y2));
            }
        }
        m
    };

    Ok(matrix)
        
}

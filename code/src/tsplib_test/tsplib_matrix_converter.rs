use core::f32;

use tsplib::*;

use crate::data_structures::upper_row_matrix::UpperRowMatrix;

/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn euc2d(a: (f32, f32), b: (f32, f32)) -> usize {
    f32::sqrt((a.0 - b.0).powf(2.0) + (a.1 - b.1).powf(2.0)) as usize
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn max2d(a: (f32, f32), b: (f32, f32)) -> usize {
    f32::max((a.0 - b.0).abs(), (a.1 - b.1).abs()) as usize
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn man2d(a: (f32, f32), b: (f32, f32)) -> usize {
    ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as usize
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn ceil2d(a: (f32, f32), b: (f32, f32)) -> usize {
    euc2d(a, b) + 1
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn att(a: (f32, f32), b: (f32, f32)) -> usize {
    let xd = a.0 - b.0;
    let yd = a.1 - b.1;
    let rij = f32::sqrt( (xd*xd + yd*yd) / 10.0 );
    let tij = rij.trunc();
    if tij<rij {tij as usize + 1} else {tij as usize}
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn convert_geo_to_lat_long(a: (f32, f32)) -> (f32, f32) {
    let mut deg = a.0.trunc();
    let mut min = a.0 - deg;
    let latitude_i = f32::consts::PI * (deg + 5.0 * min / 3.0 ) / 180.0;
    deg = a.1.trunc();
    min = a.1 - deg;
    let longitude_i = f32::consts::PI * (deg + 5.0 * min / 3.0 ) / 180.0;
    (latitude_i, longitude_i)
}
/// from [tsplib95 docu](http://comopt.ifi.uni-heidelberg.de/software/TSPLIB95/tsp95.pdf)
pub fn geo(a: (f32, f32), b: (f32, f32)) -> usize {
    let (latitude_i, longitude_i) = convert_geo_to_lat_long(a);
    let (latitude_j, longitude_j) = convert_geo_to_lat_long(b);
    //The distance between two different nodes i and j in kilometers is then computed as follows:
    let rrr = 6378.388;
    let q1 = f32::cos( longitude_i - longitude_j );
    let q2 = f32::cos( latitude_i - latitude_j );
    let q3 = f32::cos( latitude_i + latitude_j );
    ( rrr * f32::acos( 0.5*((1.0+q1)*q2 - (1.0-q1)*q3) ) + 1.0) as usize
}

/// assumes you give it a valid instance
pub fn matrix_from_tsplib_instance(instance: &Instance) -> Result<UpperRowMatrix<usize>, &'static str>
{
    let Some(t) = instance.type_ else {return Err("There was no Type given!");};
    if t != Type::Tsp {
        return Err("Only TSP is supported!");
    }

    let dim = instance.dimension;
    let Some(edge_weight_type) = instance.edge_weight_type else {return Err("There should be an edge weight type specified!");};
    let matrix = if edge_weight_type == EdgeWeightType::Explicit {
        let Some(edge_weight) = &instance.edge_weight else {return Err("The edge weight type was Explicit, so an edge weight should be specified!");};
        match edge_weight {
            // should be symmetric for TSP -> fill UpperRowMatrix
            EdgeWeight::FullMatrix(vec) => {
                let mut m = UpperRowMatrix::<usize>::init(0, dim);
                // fill upperrowmatrix and check for symmetry and that diagonals are zero
                for i in 0..(dim-1) {
                    for j in i..dim {
                        if i == j {
                            if vec[i*dim + j] != 0 {
                                return Err("A value in the diagonal of the FullMatrix wasn't zero!");
                            }
                            // don't fill the diagonal into the UpperRowMatrix
                        } else if vec[i*dim + j] != vec[j*dim + i] {
                            return Err("The FullMatrix wasn't symmetric!");
                        } else {
                            // here everything is fine and the matrix can be filled
                            m[[i,j]] = vec[i*dim + j];
                        }
                    }
                }
                m
            },
            // LowerCol symmetric to UpperRow -> UpperRowMatrix with vec for data can be simply created
            EdgeWeight::UpperRow(vec) 
            | EdgeWeight::LowerCol(vec) => UpperRowMatrix::<usize>::new(vec.clone(), dim),
            // symmetric to each other -> data needs to be flipped for upperrowmatrix
            //EdgeWeight::LowerRow(vec) | EdgeWeight::UpperCol(vec) => todo!(),
            // like without dia, and assume that all diagonals are zero
            EdgeWeight::UpperDiagRow(vec) 
            | EdgeWeight::LowerDiagCol(vec) => {
                // indices in vec of diagonal entries -> filter them out and use remaining vector for UpperRowMatrix
                let diag_idcs = (0..dim).map(|k| k*dim - (if k < 1 {0} else {k*(k-1)/2})).collect::<Vec<usize>>();
                let v = vec.iter().enumerate()
                    .filter_map(|(i, x)| if diag_idcs.contains(&i) {None} else {Some(*x)})
                    .collect::<Vec<usize>>();
                UpperRowMatrix::<usize>::new(v, dim)
            },
            // like without dia, but check 
            //EdgeWeight::LowerDiagRow(vec) | EdgeWeight::UpperDiagCol(vec) => todo!(),
            _ => {return Err("Not supported Edge Weight!");},
        }
    } else {
        let func = match edge_weight_type {
            EdgeWeightType::Euc2d => euc2d,
            EdgeWeightType::Max2d => max2d,
            EdgeWeightType::Man2d => man2d,
            EdgeWeightType::Ceil2d => ceil2d,
            EdgeWeightType::Att => att,
            EdgeWeightType::Geo => geo,
            _ => {return Err("Only Euc2d, Max2d, Man2d, Ceil2d, att and geo are supported as Functions for calculating the distances!");}
        };
        // use the node coords and the function to calculate distances
        let Some(node_coord) = &instance.node_coord else {return Err("A function was specified, but no node coords where given!");};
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

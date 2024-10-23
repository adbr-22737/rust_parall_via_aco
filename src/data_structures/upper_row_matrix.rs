use std::ops::{Index, IndexMut};



#[derive(Clone, Debug)]
pub struct UpperRowMatrix<T: Clone> {
    /// row-wise data filling out the upper triangular matrix where diagonals are zero and lower triangle is symmetric to upper
    data: Vec<T>,
    dim: usize
}

impl<T: Clone> UpperRowMatrix<T> {
    pub fn new(data: Vec<T>, dim: usize) -> Self {
        UpperRowMatrix {data, dim}
    }

    pub fn init(value: T, dim: usize) -> Self {
        UpperRowMatrix {
            data: vec![value; (dim-1)*dim / 2],    // there are sum 1 to dim-1 elements = (dim-1)*dim/2 elements
            dim
        }
    }

    pub fn dim(&self) -> usize {
        self.dim
    }
}

impl UpperRowMatrix<f32> {
    pub fn mult_scalar(&mut self, scalar: f32) {
        for x in self.data.iter_mut() {
            *x *= scalar;
        }
    }
}

/// access in row, column format
impl<T: Clone> Index<[usize;2]> for UpperRowMatrix<T> {
    type Output = T;

    fn index(&self, index: [usize;2]) -> &Self::Output {
        if index[0] == index[1] {
            panic!("You can't access values on the diagonal because they should stay zero (or whatever zero is for your data type)!");
        } else {
            let (row, col) = if index[0] < index[1] {(index[0], index[1])} else {(index[1], index[0])};
            // first row: row*dim + col - 1 = col - 1 because of no element at (0,0)
            // second row: row*dim + col - 2 - 1 = dim + col - 3 because first two elements not existing and first in first row not existing
            // third row: 2*dim + col - 6
            // general: row*dim + col - (sum 1 to (row+1)) = row*dim + col - (row+1)(row+2)/2
            // example: (3, 4) for dim=5: 3*5 + 4 - (4*5)/2 = 9
            // x 0 1 2 3 
            // x x 4 5 6
            // x x x 7 8
            // x x x x 9
            // x x x x x
            // => row always smaller than col
            &self.data[row*self.dim + col - ((row+1)*(row+2))/2]
        }
    }
}

impl<T: Clone> IndexMut<[usize;2]> for UpperRowMatrix<T> {
    fn index_mut(&mut self, index: [usize;2]) -> &mut Self::Output {
        if index[0] == index[1] {
            panic!("You can't change values on the diagonal because they should stay zero!");
        } else {
            let (row, col) = if index[0] < index[1] {(index[0], index[1])} else {(index[1], index[0])};
            // general: row*dim + col - (sum 1 to (row+1)) = row*dim + col - (row+1)(row+2)/2
            &mut self.data[row*self.dim + col - ((row+1)*(row+2))/2]
        }
    }
}
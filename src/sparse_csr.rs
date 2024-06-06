use std::ops::{Index, IndexMut};

use crate::has_zero_value::HasZeroValue;


#[derive(Debug, Clone, Copy)]
pub enum CsrAccessError {
    OutOfBounds,
    IndexNotFound
}

#[derive(Clone, Debug)]
pub struct SparseCSR<T> 
where T: HasZeroValue, 
{
    width: usize,
    height: usize,
    val: Vec<T>,
    // row_idx: Vec<usize>,
    col_idx: Vec<usize>,
    row_ptr: Vec<usize>,
}

impl<T: HasZeroValue> SparseCSR<T> {

    /// # Returns
    /// - the zero value of the value type of the matrix
    /// - just calls T::get_zero() where T implements HasZeroValue
    pub fn get_zero(&self) -> T {
        T::get_zero()
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// # Description
    /// - creates an empty SparseCSR Matrix with dimensions width (_num columns_) and height (_num rows_)
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            val: vec![],
            // row_idx: vec![],
            col_idx: vec![],
            row_ptr: vec![0; height+1],
        }
    }

    /// # Description
    /// - builds a SparseCSR Matrix from a dense matrix
    /// - no need to use [Self::set] all the time which would be really inefficient
    /// 
    /// # Parameter
    /// _**matrix**_ - is expected to be in format \[T; nxm\] -> flattened (_row wise_) dense matrix
    pub fn build_from_dense_matrix<I>(matrix: I, width: usize, height: usize) -> Self 
    where 
        I: IntoIterator<Item = T>,
    {
        let mut csr = Self::new(width, height);

        let mut row = 0usize;
        let mut col = 0usize;
        let mut idx_count = 0usize;

        for x in matrix {
            // for security if matrix.len() is larger than (width x height)
            if row >= height {
                break;
            }

            if ! x.is_zero() {
                csr.val.push(x);
                // increment of col has to happen before x.is_zero() -> subtract 1 again
                csr.col_idx.push(col);

                idx_count += 1;
            }

            col += 1;

            // at the end to ensure that the row_ptr is updated in the last iteration
            if col >= width {
                col = 0;
                row += 1;
                csr.row_ptr[row] = idx_count;
            }
        }

        csr
    }

    /// - triplets needs to yield triplets in the form (row, col, val) and in a **row wise manner** (flattening a matrix row-wise) so that it can be efficient
    pub fn build_from_row_col_val_triplets<I>(triplets: I, width: usize, height: usize) -> Self 
    where
        I: IntoIterator<Item = (usize, usize, T)>
    {
        let mut csr = SparseCSR::new(width, height);
        let mut last_row = 0usize;
        let mut current_idx = 0usize;

        for (row, col, val) in triplets.into_iter() {
            if row > last_row {
                // update the indices in row_ptr until we reach the new row
                for i in last_row..row {
                    csr.row_ptr[i+1] = current_idx;
                }
                last_row = row;
            }
            csr.val.push(val);
            csr.col_idx.push(col);
            current_idx += 1;
        }
        // update the last row_ptr elements that where not yet updated because the iterator stopped
        for i in last_row..height {
            csr.row_ptr[i+1] = current_idx;
        }

        csr
    }

    /// - clears all values -> only zero values contained in the matrix
    /// - width and height stay the same
    pub fn reset(&mut self) {
        self.col_idx.clear();
        self.val.clear();
        for p in self.row_ptr.iter_mut() {
            *p = 0;
        }
    }

    /// # Returns
    /// - Err(CsrAccessError) if row and col are out of bounds
    /// - Ok(res) else
    ///     - res: Ok(idx) -> idx is present
    ///     - res: Err(idx) -> a value with (row, col) would be at idx
    fn calc_idx_from_row_col(&self, row: usize, col: usize) -> Result<Result<usize, usize>, CsrAccessError> {
        // row/col < 0 not necessary since it is usize
        if row >= self.height || col >= self.width {
            return Err(CsrAccessError::OutOfBounds);
        }

        let row_begin = self.row_ptr[row];
        let row_end = self.row_ptr[row+1];

        if row_begin == row_end {
            return Ok(Err(row_begin));
        }

        let col_idx_slice = &self.col_idx[row_begin..row_end];

        Ok(match col_idx_slice.binary_search(&col) {
            Ok(idx) => Ok(row_begin + idx),
            Err(idx) => Err(row_begin + idx),
        })
    }

    /// # Description
    /// - set the value at a specific point (row,col)
    /// - will insert new data into the internal data structures -> may take some time because of moving stuff in memory
    /// 
    /// # Returns
    /// - Ok(()) if everysthign works fine
    /// - Err([CsrAccessError::OutOfBounds]) if row or col was out of bounds
    pub fn set(&mut self, row: usize, col: usize, val: T) -> Result<(), CsrAccessError> {
        if val.is_zero() {
            return Ok(());
        }

        match self.calc_idx_from_row_col(row, col) {
            Ok(res) => {
                match res {
                    Ok(found_idx) => self.val[found_idx] = val,
                    Err(desired_idx) => {
                        self.val.insert(desired_idx, val);
                        self.col_idx.insert(desired_idx, col);
                        // self.row_idx.insert(desired_idx, row);
                        // increment each pointer in row_ptr by one after the row the element was inserted into
                        for i in row+1..self.row_ptr.len() {
                            self.row_ptr[i] += 1;
                        }
                    },
                }
                Ok(())
            },
            Err(e) => Err(e),
        } 
    }

    /// # Returns
    /// - Ok(&T) if an element exists at point (row,col) -> the data can only be read
    /// - Err([CsrAccessError]) 
    ///     - if row or col was out of bounds -> ([CsrAccessError::OutOfBounds]) 
    ///     - _or_ if there is no element at (row,col) -> ([CsrAccessError::IndexNotFound])
    pub fn get(&self, row: usize, col: usize) -> Result<&T, CsrAccessError> {
        match self.calc_idx_from_row_col(row, col) {
            Ok(res) => {
                match res {
                    Ok(found_idx) => Ok(&self.val[found_idx]),
                    Err(_desired_idx) => Err(CsrAccessError::IndexNotFound),
                }
            },
            Err(e) => Err(e),
        }    
    }

    /// # Returns
    /// - Ok(&mut T) if an element exists at point (row,col) -> the data can be changed
    /// - Err([CsrAccessError]) 
    ///     - if row or col was out of bounds -> ([CsrAccessError::OutOfBounds]) 
    ///     - _or_ if there is no element at (row,col) -> ([CsrAccessError::IndexNotFound])
    pub fn get_mut(&mut self, row: usize, col: usize) -> Result<&mut T, CsrAccessError> {
        match self.calc_idx_from_row_col(row, col) {
            Ok(res) => {
                match res {
                    Ok(found_idx) => Ok(&mut self.val[found_idx]),
                    Err(_desired_idx) => Err(CsrAccessError::IndexNotFound),
                }
            },
            Err(e) => Err(e),
        }        
    }

    /// # Returns
    /// - Ok((colidx, val)) if row is not out of bounds and if there is non-zero data in this row
    ///     - read-only
    /// - Err(e) where e is [CsrAccessError::OutOfBounds] if row was out of bounds or [CsrAccessError::IndexNotFound] if there are only zeros in the row
    pub fn row(&self, row: usize) -> Result<(&[usize], &[T]), CsrAccessError> {
        if row >= self.height {
            return Err(CsrAccessError::OutOfBounds);
        }

        let row_begin = self.row_ptr[row];
        let row_end = self.row_ptr[row+1];

        if row_begin == row_end {
            return Err(CsrAccessError::IndexNotFound);
        }

        Ok((&self.col_idx[row_begin..row_end], &self.val[row_begin..row_end]))
    }

    /// # Returns
    /// - Ok((colidx, val)) if row is not out of bounds and if there is non-zero data in this row
    ///     - colidx is read only because some properties could be destroyed otherwise
    ///     - val is mutable
    /// - Err(e) where e is [CsrAccessError::OutOfBounds] if row was out of bounds or [CsrAccessError::IndexNotFound] if there are only zeros in the row
    pub fn row_mut(&mut self, row: usize) -> Result<(&[usize], &mut [T]), CsrAccessError> {
        if row >= self.height {
            return Err(CsrAccessError::OutOfBounds);
        }

        let row_begin = self.row_ptr[row];
        let row_end = self.row_ptr[row+1];

        if row_begin == row_end {
            return Err(CsrAccessError::IndexNotFound);
        }

        Ok((&self.col_idx[row_begin..row_end], &mut self.val[row_begin..row_end]))
    }
}

impl<T: HasZeroValue> Index<[usize;2]> for SparseCSR<T> {
    type Output = T;

    fn index(&self, index: [usize;2]) -> &Self::Output {
        self.get(index[0], index[1]).unwrap()
    }
}

impl<T: HasZeroValue> IndexMut<[usize;2]> for SparseCSR<T> {
    fn index_mut(&mut self, index: [usize;2]) -> &mut Self::Output {
        self.get_mut(index[0], index[1]).unwrap()
    }
}
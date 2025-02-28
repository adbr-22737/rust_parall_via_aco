fn index(&self, index: [usize;2]) -> &Self::Output {
	if index[0] == index[1] {
		panic!("...");
	} else {
		let (row, col) = if index[0] < index[1] {(index[0], index[1])} else {(index[1], index[0])};
		&self.data[row*self.dim + col - ((row+1)*(row+2))/2]
	}
}

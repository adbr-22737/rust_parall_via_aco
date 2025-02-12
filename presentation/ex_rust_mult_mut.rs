let mut arr = vec![0,1,2];
{
	let borrow1 = &mut arr;
	borrow1[0] += 1;
	// "cannot borrow `arr` as mutable more than once at a time"
	let borrow2 = &mut arr;
	borrow2[1] += 1;
	// this last use of 'borrow1' would need to be before line 6
	println!("{:?}", borrow1);
	println!("{:?}", borrow2);
}
println!("{:?}", arr); // no problem (not moved, only borrowed)

let arr = vec![0,1,2];
{ // valid underlying value -> valid reference
	let borrow = &arr;
	println!("{:?}", borrow);
}
{ // 'arr' moved in this scope
	let moved = arr;
	println!("{:?}", moved);
} // 'arr' and 'moved' are dropped here (scope ends) 
// !!! another borrow/access of 'arr' is prevented !!!
println!("{:?}", &arr); // "value borrowed here after move"

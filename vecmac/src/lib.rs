/*
macro_rule avec {
	() => {}
}
avec![];
avec!();
avec! {}
macro can be invoked with any delimiter (), {}, [].


macro_rule avec {
	(&arg1:ty, $arg2:expr, $arg3:path) => {};
	(&arg1:ty => $arg2:expr; $arg3:path) => {};
}

avec! {
	u32 => x.foo(); std::path
} matches second pattern


macro_rules! avec {
	($arg1:ty => $arg2:ident) => {
		type $arg2 = $arg1;
	};
}

avec! {
	u32 => alsou32
}

Input to macro should be syntactically valid (can be invalid rust) and output needs
to be valid rust since input is replaced with output after parsing which just checks 
syntax and that's why input just need to be syntactically valid. 
*/

/* 
macro_rules! avec {
	() => {
		let x = 42;
	};
}
fn foo() {
	avec!();
	x + 1
} 
Result: x not found in scope. identifiers inside macro completely separate from
identifiers outside macro


$($element:expr),+ : One or more expr with separator as comma. 

Vec::new() Rust allocates 16 element capacity. On push of 17th element, it 
reallocates to a capacity of twice of previous capacity so it reallocates to 
32 elements. This is performance issue when we know count is 1024 in avec![2; 1000]
So we use Vec::with_capacity 
*/
#[macro_export] // pub for macro. make macro available for other files.
macro_rules! avec {
	($($element:expr),* ) => {{
		let mut vs = Vec::with_capacity($crate::avec![@COUNT; $($element),*]);
		$(vs.push($element);)* // repeat same no of times as there are elements 
		// inside input repeatition.
		vs	
	}};
	($($element:expr,)*) => {{
		$crate::avec![$($element),*]
	}};
	($element:expr; $count:expr) => {{
		let count = $count;
		let mut vs = Vec::with_capacity(count);

		vs.resize(count, $element);
		vs	
	}};

	// For internal use, not for invocation
	(@COUNT; $($element:expr),*) => {
		<[()]>::len(&[$($crate::avec![@SUBST; $element]),*])
	};
	(@SUBST; $element:expr) => { () };
}

trait MaxValue {
	fn max_value() -> Self;
}

macro_rules! max_impl {
	($t:ty) => {
		impl $crate::MaxValue for $t {
			fn max_value() -> Self {
				<$t>::MAX
			}
		}
	};
}

max_impl!(u32);
max_impl!(i32);
max_impl!(u64);



#[test]
fn empty_vec() {
	let x: Vec<u32> = avec![];
	assert!(x.is_empty());
}

#[test]
fn single() {
	let x: Vec<u32> = avec![42];
	assert!(!x.is_empty());
	assert_eq!(x.len(), 1);
	assert_eq!(x[0], 42);
}

#[test]
fn double() {
	let x: Vec<u32> = avec![42, 43];
	assert!(!x.is_empty());
	assert_eq!(x.len(), 2);
	assert_eq!(x[0], 42);
	assert_eq!(x[1], 43);
}

#[test]
fn trailing() {
	let x: Vec<u32> = avec![42, 43, ];
	assert!(!x.is_empty());
	assert_eq!(x.len(), 2);
	assert_eq!(x[0], 42);
	assert_eq!(x[1], 43);
}

#[test]
fn clone_2() {
	let x: Vec<u32> = avec![42; 2];
	assert!(!x.is_empty());
	assert_eq!(x.len(), 2);
	assert_eq!(x[0], 42);
	assert_eq!(x[1], 42);
}


/*

($element:expr; $count:expr) => {{
	let mut vs = Vec::new();
	for _ in 0..$count {
		vs.push($element);
	}
	vs	
}};
fails b/c take substitited 2 times if $element inside the loop.

($element:expr; $count:expr) => {{
	let mut vs = Vec::new();
	let x = $element;
	for _ in 0..$count {
		vs.push(x.clone());
	}
	vs	
}}; 
Passes
*/

#[test]
fn clone_2_nonliteral() {
	let mut y = Some(42);
	let x: Vec<u32> = avec![y.take().unwrap(); 2]; 
	assert!(!x.is_empty());
	assert_eq!(x.len(), 2);
	assert_eq!(x[0], 42);
	assert_eq!(x[1], 42);
}

/// ```compile_fail
/// let x : Vec<u32> = vecmac::avec![42; "foo"]
/// ```
#[allow(dead_code)]
pub struct CompileFailTest; 


// cargo doc generated docs for our crate or macro_rule!
// int, float, bool ,char

// Integer

// rust has signed (+ and -) and unsigned integer (+ only) types of different sizes

// i8 , i16, i32, i64, i128 : signed integers

// u8, u16, u32, u64, u128 : unsigned integers

fn main(){
    let x: i32 = -64; // can hold both -ves and +ves 
    let y: u64 = 100; // only can hold +ves

    println!("signed Integer: {}",x);
    println!("Unsigned Integer: {}",y);


    // i32(32 bits) and i64(64 bits)

    // if we do exceed the limit then it overflows




// Floats [Floating Point Types]
// f32,f64
    let pi: f64 = 3.14;

    println!("Value of pi: {}",pi);

// Boolean Values : true, false;

let is_raining: bool = true;
println!("Is it raining? {}",is_raining);

// Character Type - char

let letter: char = 'a';

println!("First letter of the alphabet : {}",letter);



}
// Ownership , Borrowing and References

// Ownership
// ----
// C , C ++ -> Memory Management Control Issue [Garbage Collector]
// Garbage Collector solved this issue, but created a new issue -> Slow Performance

// [Stopping / Resuming the program]

// Ownership introduced bt Rust to solve memory safety issues and high performance at the same time

// Ownership : 
// Everyvalue has a single owner [every variable has one value, and it is it's sole owner].



// Rules :

// 1 - Each value in Rust has a variable that's its owner.
// 2 - There can be onlt one owner at a time.
// 3 - when the owner goes out of scope, the value will be dropped.
// 1 >
// fn main(){

// let s1 = String::from("RUST");
// let len = calculate_length(&s1);
// println!("Length of '{}' is {}",s1,len);

// }

// fn calculate_length(s:&String)->usize{
//     s.len()
// }
// 2 >
// fn main(){
//     let s1 = String::from("RUST");
//     let s2 = s1;
//     //  println!("{}",s1);
//      println!("{}",s2);
// }
// 3>

fn main(){
    let s1 = String::from("RUST");
    let len = calculate_length(&s1);
    println!("Length of '{}' is {}.",s1,len);
}
fn printlost(s:&String){
    println!("{}",&s1);
}
fn calculate_length(s:&String)->usize{
    s.len()
}
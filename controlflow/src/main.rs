
// Control Flow

// 1 - Conditions [If ... else]
// 2 - Repeating Actions [for , while]
#![allow(warnings)]
fn main(){

    // let age:u16 = 18;
    // if age>=18 {
    //     println!("You can drive son");
    // }
    // else{
    //     println!("You can't drive a car!");
    // }

    // let number = 6;
    // if number % 4 == 0{
    //     println!("The number is divisible by 4");
    // }
    // else if number % 3 == 0{
    //     println!("The number is divisible by 3");
    // }
    // else if number%2 ==0{
    //     println!("The number is divisible by 2");
    // }
    // else {
    //     println!("The number is not divisible by 2,3 and 4");
    // }

    let condition = false;
    let number = if condition {5} else {6};

    println!("Number : {number}");

}

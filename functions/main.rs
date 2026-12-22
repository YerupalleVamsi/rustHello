// all function / variables should be in snake case
// snake_case : hello_world
// kebab-case : hello-world
fn main(){

    hello_world();
    tell_height(184);
    human_id("Vamsi",20,184.2);
    let _x: i32 = {
        let price: i32 = 5;
        let qty: i32 = 10;
        price * qty
    };
    println!("Result is : {}", _x);

    // add(2,3);

    let y:i32 = add(2,3);
    println!("Res : {}",y);
    println!("The result is : {}", add(4,6));

    // calling the BMI function
    let weight: f64 = 94.6;
    let height: f64 = 1.84;
    let bmi = cal_bmi(weight,height);
    println!("The BMI is: {}",bmi);
}
// Hoisting - can call function from anywhere in your code 
fn hello_world(){
    println!("Hello, Rust 🦀");
}

fn tell_height(height: i32){
    println!("My height : {}",height);
}

fn human_id(name: &str, age:u32, height: f32){

    println!("My name is : {}, I am {} years old and my height is {} cm.",name,age,height);


    // Expressions and statements

    // Expression : Anything that returns a value

    // statement : Anything that does not return a value
   
    // Expression
    // ------
    // 5
    // true & false
    // add(3,4)
    // if condition {value1} else {value2}
    // ({code})
}

fn add(a:i32,b:i32)->i32{

    a+b

}

 // Almost all statments in Rust end with ;
// 1 Variable declearations
// 2 function definitions
// 3 control flow statments: if condition{/*code*/}
//                           else {/*code*/} , while{/*code */}
// BMI = weight(kg)/height(m)^2

fn cal_bmi(weight:f64,height:f64)->f64{

    weight / (height * height)

}

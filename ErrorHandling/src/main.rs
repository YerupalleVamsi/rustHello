// Error Handling [2 ways]
//  fn divide(numerator:f64,denominator:f64)->Option<f64>{
//         if denominator == 0.0{
//             None
//         }
//         else {
//             Some(numerator/denominator)
//         }
//     }
 fn divide(numerator:f64,denominator:f64)-> Result<f64,String>{
    if denominator  == 0.0
    {

        Err("cannot divide by 0".to_string())
    }
    else {
        Ok(numerator/denominator)
    }

 }
fn main() {
    // // Approach 1
    // enum Option<T>{ // Define the generic operation type
    //     Some(T), // Represents a value
    //     None, // Represents no value
    // }
   
    // let res = divide(10.0, 0.0);
    // match res{

    //     Some(x)=> println!("Result : {}",x),
    //     None => println!("cannot divide by 0"),
    // }

    match divide(1.0, 2.0){
        Ok(result)=>println!("Result: {}",result),
        Err(err)=>println!("Error: {}",err),
    }

}

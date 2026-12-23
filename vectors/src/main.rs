fn main() {
   
//    let _v:Vec<i32>  = Vec::new() ;

//    let _the_vec:Vec<i32> = vec![1,2,3];

//    let mut _ve:Vec<i32> = Vec::new();
//    _ve.push(6);
//    _ve.push(7);

//    for elements in _ve{
//     print!("{elements} ")
//    }
//    println!();

    let mut _v:Vec<i32> = vec![1,2,3];

    let third = &_v[2]; // Direct indexing

    println!("{third}");

    let mut _third = _v.get(2);

    // println!("{}",_third);

}

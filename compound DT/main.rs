// compound Data Types
// arrays, tuples , slices  and strings 

// Arrays 

fn main(){

    let numbers: [i32;5] = [1,2,3,4,5];
    println!("Numbers : {:?}",numbers);

    // let mix = [1,2,"apple",true];
    // println!("{:?}",mix);

    let fruits : [&str;3] = ["Apple","banana","Orange"];

    println!("Fruits Array: {:?}",fruits);
    println!("Fruit 1: {}",fruits[0]);
    println!("Fruit 2: {}",fruits[1]);
    println!("Fruit 3: {}",fruits[2]);

    // tuples

    let human : (String,i32,bool)= ("Alice".to_string(),30,false);

    println!("Human Tuple: {:?}",human);


    let my_mix_tuple = ("Kratos",23,true,[1,2,3,4,5]);

    println!("My mix Tuple: {:?}",my_mix_tuple);


    // Slices : dynamic contiguous sequence of elements

    let number_slices:&[i32] = &[1,2,3,4,5];
    println!("My number Slices : {:?}",number_slices);

    let animal_slices:&[&str] = &["Lion","Elephant","Tiger"];
    println!("My Animal Slices : {:?}",animal_slices);

    let book_slices:&[&String] = &[&"IT".to_string(),&"Dune".to_string(),&"Son".to_string()];
    println!("My Book Slices : {:?}",book_slices);


    // Strings vs String Slices (&str)

    // A - Strings [growable, mutable, owned string type]

    let mut stone_cold: String = String::from("Hell, ");

    stone_cold.push_str("Yeah!");

    println!("Stone Cold Says: {}",stone_cold);

    // B - &str (String Slice)

    let string : String = String::from("Hello, World!");
    let slice : &str = &string[0..5];

    println!("Slice Value: {}",slice);
    

}
// Loops
fn main() {
    // Loop keyword
    // loop{
    //      println!("Hello, world!");
    // }
//    let mut counter = 0;
//    let result = loop{
//     counter+=1;
//     if counter == 10{
//         break counter * 2;
//     }
//    };
//    println!("The result is {result}");

    // nested loops with labelling

    // let mut count = 0;
    // 'counting_up: loop{
    //     println!("count :{count}");
    //     let mut remaining = 10;
    //     loop{
    //         println!("remaining: {remaining}");
    //         if remaining == 0{
    //             break;
    //         }
    //         if count == 2{
    //             break 'counting_up;
    //         }
    //          remaining-=1;
    //     }
    //     count+=1;
       

    // }

    let mut number = 3;
    while number!=0{
        println!("Number : {number}");
        number-=1;
    }
    println!("End");

    // # Looping through a collection with for loop

    let a = [1,2,3,4,5,6,7];

    for element in a{
        print!("{element} ");
    }
    println!();

}

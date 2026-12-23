use::std::collections::HashMap;
fn main() {
   let mut score = HashMap::new();
   score.insert(String::from("Blue"),10);
   score.insert(String::from("Yellow"),2);

   let team_name = String::from("Blue");
   let scores = score.get(&team_name).copied().unwrap_or(0);

   println!("{team_name}: {scores}");

    for (key,value) in &score{
        println!("{key}: {value}");
    }


}

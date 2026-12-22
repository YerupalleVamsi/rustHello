// References and Borrowing
// Safety and Performance
// Borrowing and references are powerful concepts

// Understanding References

// fn main(){
//     println!("Hello, World!");

//     let mut _x: i32 = 5;
//     let _r: &mut i32 = &mut _x;
//     *_r += 1;
//     // println!("Value of _x : {}", _x);
//     println!("Value of _r: {}", _r);

// }

// 1 mutable reference or many immutable references

fn main(){
    let mut account = BankAccount{
        owner: "Alice".to_string(),
        balance: 115.55,
    };
    // Immutable borrow to check the balance
    account.check_balance();
    // mutable borrow to withdraw the money
    account.withdraw(45.5);

    account.check_balance();
}

struct BankAccount{
    owner: String,
    balance: f64,
}

impl BankAccount{
    fn withdraw(&mut self, amount:f64){
        println!("withdrawing {} from account owned by {}", amount,self.owner);
        self.balance-=amount;
    }
    fn check_balance(&self){
        println!("Account owned by {} has a balance {}",self.owner,self.balance);
    }
}
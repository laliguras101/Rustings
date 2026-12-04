enum Coin{
    Penny,
    Nickel,
    Dime,
    Quater,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn main() {
    println!("Hello, world!");
    let ram = value_in_cent(Coin::Quarter);
    println!("ram has {ram} cents");
}
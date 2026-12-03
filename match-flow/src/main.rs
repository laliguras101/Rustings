enum Coin{
    Penny,
    Nickel,
    Dime,
    Quater,
}

fn value_in_cent(coin:Coin) -> u8{
    match coin{
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quater => 25,
    }
}
fn main() {
    println!("Hello, world!");
    let ram = value_in_cent(Coin::Dime);
    println!("ram has {ram} cents");
}
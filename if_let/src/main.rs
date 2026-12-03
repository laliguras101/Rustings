#[derive(Debug)]
enum State {
    Alabama,
    Alaska,
    California,
    Texas,
}

impl State {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            State::Alabama => year >= 1819,
            State::Alaska => year >= 1959,
            State::California => year >= 1850,
            State::Texas => year >= 1845,
        }
    }
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(State),
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn main() {
    let coin = Coin::Quarter(State::Alaska);

    println!("{:?}", describe_state_quarter(coin));
}
#![allow(unused)]

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    println!("{} and {}", to_string(six), to_string(none));

    // Match works with primitive types too!
    let i = 32;
    let i = match i {
        2 => 1,
        _ => 0,
        other => 0,
    };
    println!("{i}")
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn to_string(x: Option<i32>) -> String {
    match x {
        None => String::from("None"),
        Some(i) => i.to_string(),
        // With the 'other' or '_' value we take any other case.
    }
}

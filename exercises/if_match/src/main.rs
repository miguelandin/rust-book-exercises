fn main() {
    let config_max = Some(3u8); // value 3 of type u8
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    }

    if let Some(a) = do_something(Some(String::from("hola"))) {
        println!("{a}");
    }

    if let Some(a) = do_something(None) {
        println!("{a}");
    }
}

// another alternative of taking just one value of a type with many values, without using match is
// by using the if let or let...else syntax, which is more sugary but less verbose
fn do_something(a: Option<String>) -> Option<String> {
    let Some(texto) = a else {
        return None;
    };

    Some(String::from(texto + "mundo"))
}

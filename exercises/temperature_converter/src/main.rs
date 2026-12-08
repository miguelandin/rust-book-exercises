const CELSIUS_TO_FARENHEIT_RATIO: f64 = 9. / 5.;
const BASE_FARENHEIT: f64 = 32.;
use std::io;

fn main() {
    loop {
        println!("1. Celsius to Farenheit");
        println!("2. Farenheit to Celsius");
        println!("3. Quit");

        let user_input = read_user_input("user option");

        if user_input == 1. {
            println!(
                "{}ºF",
                celsius_to_farenheit(read_user_input("convert to farenheit"))
            );
        } else if user_input == 2. {
            println!(
                "{}ºC",
                farenheit_to_celsius(read_user_input("convert to farenheit"))
            );
        } else if user_input == 3. {
            break;
        } else {
            continue;
        }
    }
}

fn read_user_input(message: &str) -> f64 {
    println!("{message}:");
    let mut u_input = String::new();
    io::stdin()
        .read_line(&mut u_input)
        .expect("Failed to read user input");

    let u_input: f64 = match u_input.trim().parse() {
        Ok(num) => num,
        Err(_) => -1.,
    };

    u_input
}

fn celsius_to_farenheit(celsius: f64) -> f64 {
    celsius * CELSIUS_TO_FARENHEIT_RATIO + BASE_FARENHEIT
}

fn farenheit_to_celsius(farenheit: f64) -> f64 {
    (farenheit - BASE_FARENHEIT) / CELSIUS_TO_FARENHEIT_RATIO
}

fn main() {
    println!("Hello, world!");
    print_labeled_measurement(1000, 'W');
    another_function(plus_one(five()));
}


fn another_function(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is {value}{unit_label}");
}

// functions don't need return
fn five() -> i32 {
    5 //don't put semicollon here, it would be a statement instead of an expression
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

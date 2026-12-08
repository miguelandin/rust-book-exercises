fn main() {
    println!("first loop: {0}", return_loop());
    other_loop();
    reverse_for();
}

fn return_loop() -> u32 {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            // use break followed by a value as a return
            break counter * 2;
        }
    };
    result
}

fn other_loop() {
    let mut count = 0;

    // you can give names to loops using `'` at the beggining
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                // then with those tags, it's posible to break especified loops
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}

fn reverse_for(){
    for i in (1..4).rev(){
        println!("{i}");
    }
}

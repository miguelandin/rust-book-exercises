use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <n:u32>", args[0]);
        std::process::exit(1);
    }

    let n: u32 = args[1].parse().expect("Type a number!");
    println!("{0}'th fibonacci number is {1}", n, fibonnacci(n));
}

fn fibonnacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut res = 1;
    let mut prev = 0;

    for _ in 0..n {
        let temp = res;
        res += prev;
        prev = temp;
    }

    res
}

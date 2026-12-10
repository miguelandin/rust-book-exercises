#![allow(unused)]
fn main() {
    // String literals (str) are faster and efficient but immutable.
    // This types of string are saved in the static memory of the binary (.rodata)
    // In the other hand, String variables are allocated in the heap:
    let mut s = String::from("hello");
    s.push_str(", word!");
    println!("{s}");

    // When a value that point to the heap (like a String) is copied by another variable,
    // the original variable goes out of scope, in C++ words, it uses std::move by default.
    // Because Rust uses "move" instead of "copy", code is faster by default
    let a = String::from("Hello");
    let b = a;
    // println!("{a}"); this would not compile
    println!("{b}");

    // If a copy of the Object is needed, you can use the method .clone().
    // Using this method help's the programmer see wich parts of the code are more expensive.
    let c = b.clone();
    let c = String::from("Hola");
    println!("{b} {c}");

    let (c, len) = calculate_length(c);
    println!("{c}, length: {len}");

    // Using references is better.
    println!("{0}", str_len(&c))
}

// In rust you can return tuples.
// This is an anoying way of dealing with ownership.
fn calculate_length(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

// The correct way is borrowing with amptersand (aftersun).
// just as variables, references are immutable by default, and needs the mut word.
// You can not have two mutables references to a value
fn str_len(s: &String) -> usize {
    s.len()
}

// the scope of mutable immutable variables ends with its last use
// let mut s = String::from("Hello")
// let r1 = &s
// let  r2 = &s
// println!("{r1}, {r2}");
// let r3 = &mut s;
// println!("{r3}");

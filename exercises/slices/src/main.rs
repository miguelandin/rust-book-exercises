fn main() {
    let mut s = String::from("Hola Mundo");
    println!("{}", firts_word(&s));
    slice();
    let word = better_first_word(&s);
    // s.clear(); error!
    println!("{word}");
    s.clear();
}

// This way we can get the index of the last char of the first word.
// This approach comes with many issues cause reasons
fn firts_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    s.len()
}

// Luckily, we can use slices
// With slices we take a reference to a portion of the object, in this case, a String
// Note: ..5 and 0..5 are the same, and you can take the last part of the slice by using ..len, and
// 0..len would mean the same as .., the whole thing.
fn slice() {
    let s = String::from("Hello World!");
    let hello = &s[0..5];
    let world = &s[6..=11];

    println!("{hello} {world}");
}

fn better_first_word(s: &str) -> &str {
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    s // doing &s[..] and &s are not the same: &s is a pointer to the whole object, while
           // &s[..] it's a fat pointer
}

// String literals are slices of a specefic point of the binary, that's why they are immutable
// references

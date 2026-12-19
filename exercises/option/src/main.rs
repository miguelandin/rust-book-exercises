#[allow(unused)]
fn main() {
    let some_number = Some(5);
    let some_char = Some('a');
    let absent_number: Option<i32> = None;
}

// Option<T> and T are different types, the compiler won’t let us use an
// Option<T> value as if it were definitely a valid value.
/*
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    let sum = x + y;
*/
// You have to convert an Option<T> to a T before you can perform T operations with it.
// Everywhere that a value has a type that isn’t an Option<T>, you can safely assume that the value isn’t null.

#![allow(unused)]
fn main() {
    let black = Color(0, 0, 0);
    let origin = Vector3f(0., 0., 0.);

    // this is how we access values
    println!("{0}", origin.0);

    // Unlike tuples, tuple structs require you to name the type of the struct when you destructure them
    let Color(r, g, b) = black;
    println!("{r} {g} {b}");
}

// Rust also supports structs that look similar to tuples called tuple structs
struct Color(i32, i32, i32);
struct Vector3f(f32, f32, f32);

// Each struct you define is it's own type even if they have the exact same variables.

// There are also unit type, which as the unit type, they don't have any value (), the are defined
// without {} and it's use can be used when you need to implement a trait on some type but without
// any value, (like Alive in an ECS)
struct Alive;

fn fake_main() {
    let subject = Alive;
}

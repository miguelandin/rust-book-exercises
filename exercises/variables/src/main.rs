fn main() {
    let mut x = 5;
    println!("The value of x is {x}");
    x = 6;
    println!("The value of x is {x}");

    let tup: (i32, f64, char) = (500, 6.4, 'h'); // tuple

    let (x, y, z) = tup;

    println!("{x}\n{y}\n{z}");

    let _null = (); // null type?
    println!("{0}{1}", tup.0, tup.1); // accesing tuple values

    let _array = [1, 2, 3, 4, 5, 6]; // array's sice dont mut and they are allocated on the stack

    const ARRAY_SIZE: usize = 4;
    let array_2: [char; ARRAY_SIZE] = ['h', 'o', 'l', 'a']; // defining array type and size
    for i in 0..ARRAY_SIZE {
        print!("{0}", array_2[i]);
    }
    println!();

    for chr in array_2.iter().rev() {
        print!("{chr}");
    }

    println!();
}

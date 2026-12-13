#![allow(unused)]

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// To define the function within the context of Rectangle, we start an impl (implementation) block for Rectangle.
// Everything within this impl block will be associated with the Rectangle type.
// All functions defined within an impl block are called associated functions
impl Rectangle {
    // the &self is actually short for self: &Self.
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, rect: &Rectangle) -> bool {
        rect.area() <= self.area()
    }

    // This is how we create constructors. There is no special word (like "new") built in the
    // language for constructors, son it can have wathever name you want
    fn square(size:u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle{
        width: 100,
        height: 10,
    };

    // Constructor kinda?
    let square = Rectangle::square(64);

    // wow you can do this, so all asociated functions are Static?
    Rectangle::can_hold(&rect2, &rect1);

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );

    if rect1.width() {
        println!("Width higher than 0");
    }

    if rect1.can_hold(&rect2) {
        println!("{rect1:?} can hold {rect2:?}", );
    }
}

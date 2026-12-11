// We have to explicitly opt in to make the debug functionality available for our struct.
#[derive(Debug)]
struct Rect {
    width: u32,
    height: u32,
}

fn main() {
    let rect = Rect {
        width: dbg!(30 * 10),
        height: 50,
    };

    println!("The area of the rect is: {0} pixels", area(&rect));

    // Side Note: we can print Struct by using the debug mode of print!
    println!("{rect:#?}");

    // we can also use the dbg! macro but the print would be an stdcerr instead of a stdout
    // the Debug trait is really usefull for debugging
    dbg!(&rect);
}

// Pass it by reference, otherwise the value would have been taken ownership and lost
// Note: use structs as much as possible to make functions more legible
fn area(rect: &Rect) -> u32 {
    rect.width * rect.height
}

// In one way, this program is better. Tuples let us add a bit of structure, and we’re now passing just one argument. But in another way, this version is less clear: Tuples don’t name their elements, so we have to index into the parts of the tuple, making our calculation less obvious.
/*
fn main(){
    let rect = (30,50);
    println!("The area of the rect is: {0} pixels", area(rect));
}

fn area(dimensions: (u32,u32))-> u32{
    dimensions.0 * dimensions.1
}
*/
// This version haves the issue that we can't know exactly the context of the parameters of area()
/*
fn main() {
    let width:u32 = 30;
    let height:u32 = 50;

    let area = area(width, height);
    println!("The area of the rect is: {0} pixels", area);
}

fn area(width:u32, height:u32)->u32{
    width * height
}
*/

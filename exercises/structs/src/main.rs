#![allow(unused)]
fn main() {
    // To use a Struct, we need to make an instance of it, giving the values of each variable by
    // key: value
    // The order of the fields especified doesn't matter.
    let user1 = User {
        username: String::from("someUsername123"),
        sign_in_count: 1,
        email: String::from("someMail@example.com"),
        active: true,
    };

    // To access values of the instance, we use `.`
    println!("{0}", user1.email);

    // To change a value from a Struct we have to make it mut when instaced
    // user1.email = String::from("anothermail@example.com");
    // Rust does not allow us to make only certain values mutables of the struct, all or nothing

    // We can create another instance with the same values not escipified beforehand from other
    // instances of the same Struct:
    let user2 = User {
        username: String::from("antoherUsername321"),
        // This field should come at last and without comma
        // Keep in mind that, by doing this, we are moving the data from user1 to user2 so the heap
        // memory data from user1 (the strings (only email)) is no longer available.
        // Remember that the u64, and bool value are type Copy, so they are kept in user1
        ..user1
    };
}

// Structs are like tuples but more flexible becuase each value is named.
// A struct's name should describe the significance of the data grouped in it.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// If the variable used in the struct haves the same value, we can pass them just like this:
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        sign_in_count: 1,
        email,
        username,
    }
}

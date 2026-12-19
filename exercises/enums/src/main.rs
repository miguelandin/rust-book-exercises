#![allow(unused)]
// An enum value can only be one of its variants.
fn main() {
    let home = IpAddrKind::V4(Ipv4Addr([127, 0, 0, 0]));
    let six = IpAddrKind::V6(Ipv6Addr(String::from("::1")));
}

struct Ipv4Addr([u8; 4]);

struct Quadrant([u8; 4]);

struct Ipv6Addr(String);

enum IpAddrKind {
    // here we are giving a value for each kind of the IpAddrKind enum
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

// We can then, for instance, define a function that takes any type of the enum:
fn route(ip: IpAddrKind) {}

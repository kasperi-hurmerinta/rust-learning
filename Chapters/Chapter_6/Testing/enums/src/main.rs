enum IpAddrKind {
    V4,
    V6
}

fn route(ip_kind: &IpAddrKind) -> bool {
    if ip_kind == "V6" {
        true
    } else {
        false
    }
}

fn main() {
    println!("Hello, world!");
    route(&IpAddrKind::V6);
}

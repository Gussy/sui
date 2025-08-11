extern crate libsui;

use libsui::find_section;

fn main() {
    let data = find_section("test").unwrap();

    if data != "test".as_bytes() {
        panic!("Unexpected data: {:?}", data);
    }
}

extern crate libsui;

use libsui::find_section;

fn main() {
    let data_a = find_section("__SUI").unwrap();
    if data_a != "test".as_bytes() {
        panic!("Unexpected data: {:?}", data_a);
    }

    let data_b = find_section("__SUI_123").unwrap();
    if data_b != "test".as_bytes() {
        panic!("Unexpected data: {:?}", data_b);
    }
}

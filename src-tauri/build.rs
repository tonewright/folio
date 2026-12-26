#[path = "src/bottle.rs"]
mod bottle;
#[path = "src/fixtures.rs"]
mod fixtures;
fn main() {
    fixtures::generate(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()));
    tauri_build::build()
}

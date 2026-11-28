#![allow(dead_code)]

#[path = "../../src/backend.rs"]
mod backend;

fn main() {
    let _ = backend::Backend::start();
}

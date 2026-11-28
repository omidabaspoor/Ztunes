#![allow(dead_code)]

#[path = "../../src/native_signin.rs"]
mod native_signin;
#[path = "../../src/backend.rs"]
mod backend;

fn main() {
    let _ = backend::Backend::start();
}

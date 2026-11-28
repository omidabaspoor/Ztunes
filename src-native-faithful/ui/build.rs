fn main() {
    println!("cargo:rerun-if-changed=../src/main.slint");
    slint_build::compile("../src/main.slint").expect("compile native Ztunes UI");
}

fn main() {
    println!(
        "cargo:rustc-link-search={}",
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")
    );
    println!("cargo:rerun-if-changed=rwtext_hook.x");
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}

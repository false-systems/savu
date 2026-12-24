// Compile the archived adapter in the test module without changing its digest.
// include! cannot place inner module docs after another item.
fn main() {
    let path = "../df-admission/src/main.rs";
    println!("cargo:rerun-if-changed={path}");
    let src = std::fs::read_to_string(path).unwrap();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("adapter.rs"), src.replace("//!", "//")).unwrap();
}

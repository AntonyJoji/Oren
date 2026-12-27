fn main() {
    println!("cargo:rerun-if-changed=../../assets/oren.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/oren.ico");
        res.compile().expect("failed to embed oren.ico resource");
    }
}

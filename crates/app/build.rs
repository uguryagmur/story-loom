//! Gives the Windows program its icon and what Explorer shows under Details.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let icon = "../../assets/brand/storyloom.ico";
        println!("cargo::rerun-if-changed={icon}");
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", "StoryLoom")
            .set("FileDescription", "StoryLoom")
            .set("LegalCopyright", "Copyright 2026 Ugur Yagmur, MIT licence")
            .compile()
            .expect("the resource compiler of the Windows SDK runs");
    }
}

fn main() {
    // Rebuild the Windows resource (icon) when the icon set changes.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}

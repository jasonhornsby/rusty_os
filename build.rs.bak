use std::path::Path;

fn main() {
    // Environment variable that has the current working directory
    let local_path = Path::new(env!("CARGO_MANIFEST_DIR"));

    // Use custom linker script
    // This tells cargo to add the `-C link-arg=-T./linker.ld` argument.
    println!(
        "cargo:rustc-link-arg-bins=-T{}",
        local_path.join("linker_script.ld").display()
    );

    // Tell Cargo to re-run this build script if the linker script changes
    println!(
        "cargo:rerun-if-changed={}",
        local_path.join("linker_script.ld").display()
    );
}

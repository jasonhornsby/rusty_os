fn build_stage() -> ExitStatus {}

fn main() -> io::Result<{}> {
    // Force rerun every time
    println!("cargo::rerun-if-changed=nonexistent.file");

    println!("cargo::rerun-if-changed=image.bin");
}

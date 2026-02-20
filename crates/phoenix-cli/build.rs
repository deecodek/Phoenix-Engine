fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get rustc version
    let rustc_version = rustc_version::version()?;
    println!("cargo:rustc-env=VERGEN_RUSTC_SEMVER={}", rustc_version);
    
    // Re-run if rustc changes
    println!("cargo:rerun-if-changed=build.rs");
    
    Ok(())
}

fn main() {
    println!("cargo:rerun-if-changed=assets");
    if cfg!(target_env = "gnu") {
        // windres loses quoting around embed-resource's include path in spaced directories.
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
        let result = std::process::Command::new("windres")
            .args(["-i", "assets/app.rc", "-O", "coff", "-o"])
            .arg(&out)
            .status()
            .unwrap();
        assert!(result.success());
        println!("cargo:rustc-link-arg={}", out.display());
    } else {
        embed_resource::compile("assets/app.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}

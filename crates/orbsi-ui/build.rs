fn main() {
    println!("cargo:rustc-check-cfg=cfg(t_embedded_core)");
    println!("cargo:rerun-if-env-changed=T_EMBED_BINARIES");

    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../../assets/orbsi.ico");
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../../assets/orbsi.ico");
        res.set("ProductName", "T");
        res.set("FileDescription", "T · 轻量级 Windows 纯 TUN 代理客户端");
        res.set("LegalCopyright", "Copyright (c) 2026 T Contributors");
        if let Err(err) = res.compile() {
            panic!("failed to embed Windows icon resource: {err}");
        }
    }

    if std::env::var("T_EMBED_BINARIES").ok().as_deref() == Some("1") {
        let manifest_dir = std::path::PathBuf::from(
            std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"),
        );
        let root = manifest_dir
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root");
        let mihomo = root.join("core").join("mihomo.exe");
        let manifest = root.join("core").join("core-manifest.json");
        let helper = root.join("target").join("release").join("T-helper.exe");
        for p in [&mihomo, &manifest, &helper] {
            if !p.is_file() {
                panic!("T_EMBED_BINARIES=1 but missing {}", p.display());
            }
            println!("cargo:rerun-if-changed={}", p.display());
        }
        println!("cargo:rustc-cfg=t_embedded_core");
        println!("cargo:rustc-env=T_EMBED_MIHOMO_PATH={}", mihomo.display());
        println!("cargo:rustc-env=T_EMBED_MANIFEST_PATH={}", manifest.display());
        println!("cargo:rustc-env=T_EMBED_HELPER_PATH={}", helper.display());
    }
}

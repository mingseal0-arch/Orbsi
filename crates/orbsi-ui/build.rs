fn main() {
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
}

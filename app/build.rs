fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "WhatsAppRS");
        res.set("FileDescription", "WhatsAppRS standalone window");
        res.set("LegalCopyright", "MIT License");
        res.compile()
            .expect("failed to embed the Windows icon and version info");
    }
}

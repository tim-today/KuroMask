fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/app_icon.ico");
        res.set("ProductName", "KuroMask");
        res.set("FileDescription", "KuroMask Multi-Fingerprint Browser Studio");
        res.set("LegalCopyright", "Copyright (c) KuroMask Contributors");
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource compile skipped: {}", err);
        }
    }
}

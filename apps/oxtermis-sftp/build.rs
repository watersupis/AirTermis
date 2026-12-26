fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../oxtermis/assets/icon.ico");
        res.set("ProductName", "OxTermis SFTP");
        res.set("FileDescription", "OxTermis Standalone SFTP File Manager");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {e}");
        }
    }
}

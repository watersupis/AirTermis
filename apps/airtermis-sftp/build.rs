fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../airtermis/assets/icon.ico");
        res.set("ProductName", "AirTermis SFTP");
        res.set("FileDescription", "AirTermis Standalone SFTP File Manager");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {e}");
        }
    }
}

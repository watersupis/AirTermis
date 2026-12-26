fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../hypershell/assets/icon.ico");
        res.set("ProductName", "HyperShell MCP Server");
        res.set("FileDescription", "HyperShell Standalone Headless MCP Server");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {e}");
        }
    }
}

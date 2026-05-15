fn main() {
    #[cfg(windows)]
    {
        let icon_path = "assets/app.ico";

        if std::path::Path::new(icon_path).exists() {
            let mut res = winresource::WindowsResource::new();

            res.set_icon(icon_path);
            res.set("OriginalFilename", "filetruth.exe");
            res.set("FileDescription", "FileTruth - tiny real file extension detector");
            res.set("ProductName", "FileTruth");
            res.set("CompanyName", "FileTruth Contributors");
            res.set("LegalCopyright", "Copyright © FileTruth Contributors");

            if let Err(e) = res.compile() {
                println!("cargo:warning=failed to compile Windows resource: {e}");
            }
        } else {
            println!("cargo:warning=assets/app.ico not found, building without icon");
        }
    }
}
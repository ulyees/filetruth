fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/app.ico");
    res.set("FileDescription", "FileTruth - tiny real file extension detector");
    res.set("ProductName", "FileTruth");
    res.set("OriginalFilename", "filetruth.exe");

    if let Err(e) = res.compile() {
        // 不让图标资源问题阻断普通开发编译；release 前请确保 Windows SDK/rc.exe 可用。
        eprintln!("warning: failed to embed Windows resource: {e}");
    }
}

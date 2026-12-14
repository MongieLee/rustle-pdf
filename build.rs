fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Rustle");
        res.set("FileDescription", "Rustle");
        res.compile().expect("嵌入 Windows 应用资源失败");
    }
}

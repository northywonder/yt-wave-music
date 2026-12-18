fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("FileDescription", "YT Music");
        res.set("ProductName", "YT Music");
        res.set("InternalName", "YT Music");
        res.set("OriginalFilename", "ytm-desktop.exe");
        res.compile().expect("Failed to compile Windows resources");
    }
}

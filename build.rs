fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    // FileDescription is the name Task Manager and the startup apps list show.
    let mut r = winresource::WindowsResource::new();
    r.set("FileDescription", "Blurry Taskbar Icon Fix")
        .set("ProductName", "Blurry Taskbar Icon Fix")
        .set("FileVersion", "1.0")
        .set("ProductVersion", "1.0")
        .set("OriginalFilename", "BlurryTaskbarIconFix.exe")
        .set_icon("assets/app.ico");
    r.compile().expect("could not embed the icon and version information");
}

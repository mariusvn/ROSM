//! Windows: embeds the icon in rosm.exe, so Explorer, the Start menu and the installer's shortcuts show it
//! (the window icon alone only appears once the program runs).

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/logo/rosm.ico");
        resource.compile().expect("embedding the icon in rosm.exe");
    }
    println!("cargo:rerun-if-changed=assets/logo/rosm.ico");
}

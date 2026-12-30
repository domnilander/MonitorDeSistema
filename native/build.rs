#[cfg(windows)]
fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");

    let mut resources = winres::WindowsResource::new();
    resources.set_icon("assets/logo.ico");
    resources
        .compile()
        .expect("não foi possível incorporar o ícone do Monitor de sistema");
}

#[cfg(not(windows))]
fn main() {}

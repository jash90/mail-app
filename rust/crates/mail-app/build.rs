//! Gives the Windows program its icon and its version.

fn main() {
    println!("cargo:rerun-if-changed=windows");
    let version = env!("CARGO_PKG_VERSION");
    let macros = [
        format!("VERSION=\"{version}\""),
        format!("VERSION_NUMBERS={},0", version.replace('.', ",")),
    ];
    // Does nothing for other systems, and without a resource compiler
    embed_resource::compile_for("windows/mail.rc", ["mail-app"], macros)
        .manifest_optional()
        .expect("windows/mail.rc");
}

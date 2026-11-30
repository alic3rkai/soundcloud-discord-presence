// Embeds the icon and version info (taken from Cargo.toml) into SoundCloudRPC.exe.
fn main() {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let numeric = format!("{},0", version.replace('.', ","));
    embed_resource::compile(
        "app.rc",
        [format!("VERSION_STR=\"{version}\""), format!("VERSION_NUM={numeric}")],
    )
    .manifest_optional()
    .unwrap();
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=app.manifest");
}

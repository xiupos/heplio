//! Compiles the schema next to the build, where the programs look first: it has this build's keys

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    println!("cargo:rustc-env=SCHEMA_DIR={out}");
    println!("cargo:rerun-if-changed=data/net.xiupos.Heplio.gschema.xml");
    if std::env::var_os("CARGO_FEATURE_SETTINGS").is_none() {
        return;
    }
    let status = std::process::Command::new("glib-compile-schemas")
        .args(["--strict", "--targetdir", &out, "data"])
        .status()
        .expect("glib-compile-schemas, from GLib, is needed to build the settings");
    assert!(status.success(), "the settings schema does not compile");
}

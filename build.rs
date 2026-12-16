fn main() {
    slint_build::compile_with_config("ui/studio.slint", slint_build::CompilerConfiguration::new().with_style("fluent".into())).expect("Compilação da interface Slint");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("installer/app.rc", embed_resource::NONE).manifest_optional().expect("Ícone Windows");
    }
    println!("cargo:rerun-if-changed=installer/assets/mito.ico");
    println!("cargo:rerun-if-changed=installer/app.rc");
}

fn main() {
    println!("cargo:rerun-if-changed=infinex.rc");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    embed_resource::compile("infinex.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

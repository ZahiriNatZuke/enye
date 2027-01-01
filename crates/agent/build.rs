fn main() {
    println!("cargo:rerun-if-changed=enye.rc");
    println!("cargo:rerun-if-changed=enye.manifest");
    println!("cargo:rerun-if-changed=../../assets/enye.ico");
    embed_resource::compile("enye.rc", embed_resource::NONE)
        .manifest_required()
        .expect("resource compilation failed");
}

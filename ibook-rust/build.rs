use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to rerun if GResource XML changes
    println!("cargo:rerun-if-changed=gresource.xml");
    println!("cargo:rerun-if-changed=src/");
    
    // Embed GResource binary at compile time (for distribution)
    // In development, we'll load from filesystem via meson
    if env::var("IBOOK_EMBED_RESOURCE").is_ok() {
        embed_resource::compile("gresource.xml");
    }
}

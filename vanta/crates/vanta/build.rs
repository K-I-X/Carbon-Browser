//! Puts the built interface inside the program, and the icon, version and manifest Windows reads.
use std::{env, fs, path::Path};

fn main() {
    let interface = Path::new("../../ui/dist");
    println!("cargo:rerun-if-changed={}", interface.display());
    assert!(
        interface.join("index.html").exists() && interface.join("search.html").exists(),
        "The interface isn't built yet. Run: cd vanta/ui && npm ci && npm run build"
    );
    let mut files = Vec::new();
    collect(interface, &mut files);
    files.sort();
    let mut table = String::from("pub const FILES: &[(&str, &[u8])] = &[\n");
    for file in files {
        let full = fs::canonicalize(&file).expect("a file that was just listed");
        let name = file.strip_prefix(interface).expect("a file inside the interface").to_string_lossy().replace('\\', "/");
        table += &format!("    ({:?}, include_bytes!({:?})),\n", format!("/{name}"), full);
    }
    table += "];\n";
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("files.rs"), table).expect("the list of files couldn't be written");

    println!("cargo:rerun-if-changed=res");
    println!("cargo:rerun-if-changed=../../brand");
    let version = env::var("CARGO_PKG_VERSION").expect("cargo sets the version");
    let numbers = version.split(['.', '-']).take(3).collect::<Vec<_>>().join(",") + ",0";
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets the folder").replace('\\', "/") + "/res";
    let resources = fs::read_to_string("res/vanta.rc").expect("res/vanta.rc");
    let resources = resources.replace("@NUMBERS@", &numbers).replace("@VERSION@", &version).replace("@HERE@", &here).replace("@BRAND@", &(here + "/../../../brand"));
    let file = Path::new(&out).join("vanta.rc");
    fs::write(&file, resources).expect("the resources couldn't be written");
    embed_resource::compile(&file, embed_resource::NONE).manifest_required().expect("the icon, version and manifest");
}

fn collect(folder: &Path, into: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(folder).expect("the built interface").flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, into);
        } else if path.extension().is_none_or(|e| e != "map") {
            into.push(path);
        }
    }
}

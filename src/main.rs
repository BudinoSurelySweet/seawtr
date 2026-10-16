use anyhow::Result;
use bumpalo::Bump;
use include_dir::{Dir, DirEntry, include_dir};
use seawtr::{
    backend::{codegen::RootGenerator, writer::Writer},
    frontend::serializer::StrToIr,
    r#macro::expander::MacroExpander,
    semantic::{declaration_grabber::DeclarationGrabber, lowerer::Lowerer},
};
use std::{fs, path::PathBuf};

static STD_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/std");

fn main() -> Result<()> {
    const FILE_PATH: &str = "playground/seawtr_src/main.sw";
    const C_SRC_PATH: &str = "playground/c_src";

    // let mut std_contents = String::new();

    // println!("{:?}", STD_DIR);

    // for file in STD_DIR.files() {
    //     println!("File std incorporato: {:?}", file.path());

    //     if let Some(contenuto) = file.contents_utf8() {
    //         println!("Contenuto:\n{}", contenuto);
    //     }
    // }

    println!("=== DEBUG INCLUDE_DIR ===");
    println!("Percorso radice interno: {:?}", STD_DIR.path());
    println!(
        "Numero elementi di primo livello: {}",
        STD_DIR.entries().len()
    );
    println!("Numero totale file ricorsivi: {}", STD_DIR.files().count());
    println!("=========================\n");

    for entry in STD_DIR.entries() {
        match entry {
            DirEntry::Dir(d) => println!("[DIR]  {}", d.path().display()),
            DirEntry::File(f) => println!("[FILE] {}", f.path().display()),
        }
    }

    // for entry in WalkDir::new(STD_DIR).into_iter().filter_map(|e| e.ok()) {
    //     let path = entry.path();

    //     if path.is_file() {
    //         let content = fs::read_to_string(path)?;

    //         std_contents.push_str(&content);
    //     }
    // }

    let file_contents = fs::read_to_string(FILE_PATH)?;
    let arena = Bump::new();
    let node_list = file_contents.to_ir(&arena)?;

    // dbg!(&node_list);

    /*
     * Expands macros
     */

    let macros = node_list.extract_macros()?;
    let node_list = node_list.expand_macros(&arena, &macros)?;

    let declarations = node_list.grab_declaration_list()?;
    let module_list = node_list.lower_from_mod_list(&declarations)?;

    // dbg!(&module_list);

    let c_root = module_list.generate_root();

    // dbg!(&c_root);

    c_root.write(PathBuf::from(C_SRC_PATH))?;

    Ok(())
}

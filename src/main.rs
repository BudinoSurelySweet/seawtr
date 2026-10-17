use anyhow::Result;
use bumpalo::Bump;
use include_dir::{Dir, include_dir};
use seawtr::{
    backend::{codegen::RootGenerator, writer::Writer},
    frontend::serializer::StrToIr,
    r#macro::expander::MacroExpander,
    semantic::{declaration_grabber::DeclarationGrabber, lowerer::Lowerer},
};
use std::{fs, path::PathBuf};

static STD_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/std");

fn main() -> Result<()> {
    const C_SRC_PATH: &str = "playground/c_src";

    let std = get_std_contents();
    let source_code = ["main.sw", "rc.sw"]
        .iter()
        .map(|file| {
            let path = format!("{}{}", "playground/seawtr_src/", file);
            fs::read_to_string(path)
        })
        .collect::<Result<Vec<String>, std::io::Error>>()?
        .join("\n");
    let source_code_with_std = format!("{}\n{}", source_code, std);

    let arena = Bump::new();
    let node_list = source_code_with_std.to_ir(&arena)?;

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

fn get_std_contents() -> String {
    let mut std_contents = String::new();

    let std_files = STD_DIR.find("**/*").unwrap().filter_map(|e| e.as_file());

    for file in std_files {
        if let Some(content) = file.contents_utf8() {
            std_contents.push_str(content);
        }
    }

    std_contents
}

use anyhow::Result;
use bumpalo::Bump;
use seawtr::{
    backend::{codegen::RootGenerator, writer::Writer},
    frontend::serializer::StrToIr,
    r#macro::expander::MacroExpander,
    semantic::{declaration_grabber::DeclarationGrabber, lowerer::Lowerer},
};
use std::{fs, path::PathBuf};

fn main() -> Result<()> {
    const FILE_PATH: &str = "playground/seawtr_src/main.sw";
    const C_SRC_PATH: &str = "playground/c_src";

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

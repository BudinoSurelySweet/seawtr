use anyhow::Result;
use bumpalo::Bump;
use seawtr::{
    codegen::RootGenerator, fn_sign_gen::FnSignGen, lowerer::Lowerer, serializer::StrToIr,
    writer::Writer,
};
use std::{fs, path::PathBuf};

fn main() -> Result<()> {
    const FILE_PATH: &str = "playground/seawtr_src/main.sw";
    const C_SRC_PATH: &str = "playground/c_src";

    let file_contents = fs::read_to_string(FILE_PATH)?;

    let arena = Bump::new();
    let node_list = file_contents.to_ir(&arena)?;

    // node_list.print();

    let fn_signatures = node_list.generate_signature_list()?;
    let module_list = node_list.lower_from_mod_list(&fn_signatures)?;

    // dbg!(&module_list);

    let c_root = module_list.generate_root();

    // dbg!(&c_root);

    c_root.write(PathBuf::from(C_SRC_PATH))?;

    Ok(())
}

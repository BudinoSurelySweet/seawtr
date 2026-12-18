pub(crate) mod ast;
pub(crate) mod backend;
pub(crate) mod error;
pub(crate) mod frontend;
pub(crate) mod keyword;
pub(crate) mod r#macro;
pub(crate) mod semantic;

use crate::{
    backend::{codegen::RootGenerator, writer::Writer},
    frontend::serializer::StrToIr,
    r#macro::expander::MacroExpander,
    semantic::{declaration_grabber::DeclarationGrabber, lowerer::Lowerer},
};
use anyhow::Result;
use bumpalo::Bump;
use include_dir::{Dir, include_dir};
use std::{
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

static STD_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/std");
const FILE_EXTENSION: &str = "swtr";

pub fn run(source_path: &str, build_path: &str) -> Result<()> {
    let std = get_std_contents();
    let source_files = collect_files(Path::new(source_path))?;
    let source_code = source_files
        .iter()
        .map(fs::read_to_string)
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

    let c_src_path = PathBuf::from(build_path);

    fs::create_dir_all(&c_src_path)?;
    c_root.write(c_src_path)?;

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

fn collect_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in WalkDir::new(dir) {
        let path = entry?.into_path();

        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some(FILE_EXTENSION) {
            files.push(path);
        }
    }

    files.sort();

    Ok(files)
}

use std::fmt;

use ustr::Ustr;

#[derive(Debug)]
pub enum Extension {
    C,
    H,
}

#[derive(Debug)]
pub struct CFile {
    pub name: Ustr,
    pub extension: Extension,
    pub content: String,
}

#[derive(Debug)]
pub struct CDir {
    pub name: Ustr,
    pub sub_dir_list: Vec<CFile>,
    pub file_list: Vec<CFile>,
}

#[derive(Debug)]
pub struct CRoot {
    pub sub_dir_list: Vec<CDir>,
    pub file_list: Vec<CFile>,
}

impl fmt::Display for Extension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Extension::C => write!(f, "c"),
            Extension::H => write!(f, "h"),
        }
    }
}

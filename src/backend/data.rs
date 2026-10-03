use ustr::Ustr;

#[derive(Debug)]
pub struct CFile {
    pub name: Ustr,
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

use crate::backend::data::CRoot;
use anyhow::Result;
use std::{fs, path::PathBuf};

pub trait Writer {
    fn write(&self, path: PathBuf) -> Result<()>;
}

impl Writer for CRoot {
    fn write(&self, path: PathBuf) -> Result<()> {
        for file in &self.file_list {
            let mut c_path = path.clone();

            c_path.push(file.name);
            c_path.add_extension(format!("{}", file.extension));

            fs::write(c_path, &file.content)?;
        }

        Ok(())
    }
}

use std::{env, io::Error, path::PathBuf};

use crate::constants::DB_FILENAME;

fn get_root_path() -> Result<PathBuf, Error>{
    let mut path = env::current_exe()?;

    path.pop(); 

    Ok(path)
}

pub fn get_queries_db_file_path() -> Result<PathBuf, Error> {
    let mut path = get_root_path()?;

    path.push(DB_FILENAME);

    Ok(path)
}
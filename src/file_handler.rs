use std::path::Path;

pub fn check_file_exists(path: &str) -> bool {
    Path::new(path).exists()
}


pub fn create_directory_if_not_exists(path: &str) -> std::io::Result<()> { 
    if !Path::new(path).exists() {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}
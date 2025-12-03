use std::fs::OpenOptions;
use std::io::{self, Write};
use chrono::Local;

pub fn log_action(action: &str, details: &str) -> io::Result<()> {
    log_to_file("log.txt", action, details)
}

fn log_to_file(filepath: &str, action: &str, details: &str) -> io::Result<()> {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let entry = format!("[{}] {}: {}\n", timestamp, action, details);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(filepath)?;

    file.write_all(entry.as_bytes())?;
    file.sync_all()?; 
    Ok(())
}
use clap::{Parser, Subcommand};
use std::io;
mod compressor;
mod decompressor;
mod file_handler;
mod utils;
mod logger;

#[derive(Parser)]
#[command(name = "rz_archiver")]
#[command(about = "Simple File Archiver in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Compress {
        input: String,
        output: String,
    },
    Decompress {
        input: String,
        output: String,
    },
    Help,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Compress { input, output } => {
            if !file_handler::check_file_exists(input) {
                eprintln!("Помилка: файл '{}' не знайдено!", input);
                return Ok(());
            }

            if let Err(e) = compressor::compress_file(input, output) {
                eprintln!("Помилка при архівації: {}", e);
            } else {
                println!("Файл успішно заархівовано у {}", output);
                logger::log_action("Архівація", &format!("{} → {}", input, output))?;
            }
        }
        Commands::Decompress { input, output } => {
            if !file_handler::check_file_exists(input) {
                eprintln!("Помилка: архів '{}' не знайдено!", input);
                return Ok(());
            }

            file_handler::create_directory_if_not_exists(output)?;

            if let Err(e) = decompressor::decompress_file(input, output) {
                eprintln!("Помилка при розархівації: {}", e);
            } else {
                println!("Архів {} успішно розпаковано у {}", input, output);
                logger::log_action("Розархівація", &format!("{} → {}", input, output))?;
            }
        }
        Commands::Help => {
            utils::print_help();
        }
    }
    Ok(())
}
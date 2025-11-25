use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use hex;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    file: PathBuf,
}

const BUFFER_SIZE: usize = 4096;

fn main() -> Result<(), io::Error> {
    let args = Args::parse();
    
    let path = args.file;
    if !path.exists() {
        eprintln!("Error: File not found at path: {}", path.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, "File not found"));
    }
    
    let mut file = File::open(&path)?;

    let mut hasher = Sha256::new();
    let mut buffer = [0; BUFFER_SIZE];
    
    println!("Calculating SHA-256 for: {}", path.display());
    
    loop {
        let bytes_read = file.read(&mut buffer)?; 
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let hash_result = hasher.finalize();
    let hash_string = hex::encode(hash_result);
    println!("\nSHA-256 Hash:\n{}", hash_string);

    Ok(())
}

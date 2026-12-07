use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use serde::Serialize;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;
use walkdir::WalkDir;
use zip::write::FileOptions;
use zip::CompressionMethod;

#[derive(Parser)]
#[command(name = "universal-archiver", about = "AI-friendly cross-platform archiver")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Output as JSON (for AI)
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Compress files or directories
    Compress {
        /// Input paths
        inputs: Vec<String>,

        /// Output archive path
        #[arg(short, long)]
        output: String,

        /// Format: zip, tar.zst
        #[arg(short, long, default_value = "zip")]
        format: String,

        /// Compression level (1-22 for zstd, 0-9 for zip)
        #[arg(short, long, default_value = "6")]
        level: i32,
    },
    /// Extract archive
    Extract {
        /// Archive path
        archive: String,

        /// Output directory
        #[arg(short, long)]
        output: String,
    },
    /// List archive contents
    List {
        /// Archive path
        archive: String,
    },
}

#[derive(Serialize)]
struct JsonOutput {
    status: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    files: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<u64>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Compress { inputs, output, format, level } => {
            compress(&inputs, &output, &format, level, cli.json)?;
        }
        Commands::Extract { archive, output } => {
            extract(&archive, &output, cli.json)?;
        }
        Commands::List { archive } => {
            list(&archive, cli.json)?;
        }
    }

    Ok(())
}

fn compress(inputs: &[String], output: &str, format: &str, level: i32, json: bool) -> Result<()> {
    match format {
        "zip" => compress_zip(inputs, output, level, json)?,
        "tar.zst" => compress_tar_zst(inputs, output, level, json)?,
        _ => anyhow::bail!("Unsupported format: {}", format),
    }
    Ok(())
}

fn compress_zip(inputs: &[String], output: &str, level: i32, json: bool) -> Result<()> {
    let file = File::create(output).context("Failed to create output file")?;
    let mut zip = zip::ZipWriter::new(BufWriter::new(file));

    let options = FileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(level as i64));

    let mut file_count = 0u64;

    for input in inputs {
        let path = Path::new(input);
        if path.is_dir() {
            for entry in WalkDir::new(path) {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    let name = path.strip_prefix(path.parent().unwrap_or(Path::new(""))).unwrap_or(path);
                    let mut file = File::open(path)?;
                    zip.start_file(name.to_string_lossy(), options)?;
                    io::copy(&mut file, &mut zip)?;
                    file_count += 1;
                }
            }
        } else if path.is_file() {
            let mut file = File::open(path)?;
            zip.start_file(path.file_name().unwrap().to_string_lossy(), options)?;
            io::copy(&mut file, &mut zip)?;
            file_count += 1;
        }
    }

    zip.finish()?;

    let out = JsonOutput {
        status: "success".to_string(),
        message: format!("Compressed {} files to {}", file_count, output),
        files: None,
        size: Some(std::fs::metadata(output)?.len()),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{}", out.message);
    }

    Ok(())
}

fn compress_tar_zst(inputs: &[String], output: &str, level: i32, json: bool) -> Result<()> {
    // Simple implementation - can be improved with multi-threading
    let file = File::create(output)?;
    let encoder = zstd::stream::Encoder::new(file, level)?;
    let mut tar = tar::Builder::new(encoder);

    for input in inputs {
        let path = Path::new(input);
        if path.is_dir() {
            tar.append_dir_all(path.file_name().unwrap_or(path.as_os_str()), path)?;
        } else {
            tar.append_path(path)?;
        }
    }

    let encoder = tar.into_inner()?;
    encoder.finish()?;

    let out = JsonOutput {
        status: "success".to_string(),
        message: format!("Compressed to {}", output),
        files: None,
        size: Some(std::fs::metadata(output)?.len()),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{}", out.message);
    }

    Ok(())
}

fn extract(archive: &str, output: &str, json: bool) -> Result<()> {
    std::fs::create_dir_all(output)?;

    if archive.ends_with(".zip") {
        let file = File::open(archive)?;
        let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
        for i in 0..zip.len() {
            let mut file = zip.by_index(i)?;
            let outpath = Path::new(output).join(file.name());
            if file.is_dir() {
                std::fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    std::fs::create_dir_all(p)?;
                }
                let mut outfile = File::create(&outpath)?;
                io::copy(&mut file, &mut outfile)?;
            }
        }
    } else if archive.ends_with(".tar.zst") || archive.ends_with(".tzst") {
        let file = File::open(archive)?;
        let decoder = zstd::stream::Decoder::new(file)?;
        let mut tar = tar::Archive::new(decoder);
        tar.unpack(output)?;
    } else {
        anyhow::bail!("Unsupported archive format");
    }

    let out = JsonOutput {
        status: "success".to_string(),
        message: format!("Extracted to {}", output),
        files: None,
        size: None,
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("{}", out.message);
    }

    Ok(())
}

fn list(archive: &str, json: bool) -> Result<()> {
    let mut files = Vec::new();

    if archive.ends_with(".zip") {
        let file = File::open(archive)?;
        let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
        for i in 0..zip.len() {
            let file = zip.by_index(i)?;
            files.push(file.name().to_string());
        }
    } else if archive.ends_with(".tar.zst") {
        let file = File::open(archive)?;
        let decoder = zstd::stream::Decoder::new(file)?;
        let mut tar = tar::Archive::new(decoder);
        for entry in tar.entries()? {
            let entry = entry?;
            if let Ok(path) = entry.path() {
                files.push(path.to_string_lossy().to_string());
            }
        }
    } else {
        anyhow::bail!("Unsupported format for listing");
    }

    let out = JsonOutput {
        status: "success".to_string(),
        message: format!("{} files", files.len()),
        files: Some(files),
        size: None,
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        for f in out.files.unwrap() {
            println!("{}", f);
        }
    }

    Ok(())
}

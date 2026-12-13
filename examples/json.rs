use anyhow::{Context, Result};
use clap::Parser;
use infer_schema::Schema;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// JSON file to infer the schema of.
    #[arg(short, long)]
    file: PathBuf,
    /// Merge maps whose number of keys exceeds this threshold.
    #[arg(short, long)]
    merge_maps: Option<usize>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let path = &cli.file;
    let file =
        BufReader::new(File::open(path).with_context(|| format!("Failed to read file {path:?}"))?);
    let value: serde_json::Value = serde_json::from_reader(file)
        .with_context(|| format!("Failed to deserialize file {path:?}"))?;

    let mut schema = Schema::infer(&value);
    if let Some(threshold) = cli.merge_maps {
        schema.merge_maps(threshold);
    }
    println!("Infered schema: {schema:#?}");

    Ok(())
}

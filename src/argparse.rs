use clap::Parser;
use std::path::PathBuf;

/// A fully customizable zip bomb creator written in Rust.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Path to where the bomb should be created
    #[arg(value_parser = expand_tilde)]
    pub path: PathBuf,

    /// Amount of layers
    #[arg(short, long, default_value_t = 7)]
    pub layers: usize,

    /// Amount of files/directories inside each layer
    #[arg(short, long, default_value_t = 100)]
    pub files: usize,

    /// Amount of bytes to write to each file (1 Megabyte = 1000000 Bytes)
    #[arg(short, long, default_value_t = 1000000)]
    pub bytes: usize,

    /// Continue automatically without any prompts
    #[arg(short, long, default_value_t = false)]
    pub yes: bool,
}

// ponytail: HOME-only tilde expansion; bare `~` and `~/...` only, not `~otheruser`.
fn expand_tilde(s: &str) -> Result<PathBuf, String> {
    match s.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
            Ok(PathBuf::from(home).join(rest.trim_start_matches('/')))
        }
        _ => Ok(PathBuf::from(s)),
    }
}

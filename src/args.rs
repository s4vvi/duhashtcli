use clap::{Parser, Subcommand, builder::PossibleValuesParser};
use crate::globals::LOG_LEVELS;
use clap_stdin::FileOrStdin;

/// Duhashtcli usage...
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Host to connect to.
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,

    /// Port to connect to. 
    #[arg(long, default_value_t = 1337)]
    pub port: u16,

    /// The log level to use.
    #[arg(
        long,
        default_value = "info",
        value_parser = PossibleValuesParser::new(LOG_LEVELS)
    )]
    pub log_level: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    QueryFile {
        /// A file with newline delimited MD5 hashes.
        #[arg(long)]
        hash_file: String,
    },
    QueryStdin {
        /// STDIN with newline delimited md5 hashes. 
        #[arg(default_value = "-")]
        stdin: FileOrStdin,
    },
    UpdateFile {
        /// A file with newline delimited MD5 hashes.
        #[arg(long)]
        hash_file: String,
    },
    UpdateStdin {
        /// STDIN with newline delimited md5 hashes. 
        #[arg(default_value = "-")]
        stdin: FileOrStdin,
    }
}

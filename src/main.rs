use anyhow::Result;
use clap::Parser;

mod utils;
mod args;
mod logger;
mod globals;
mod client;
mod stream;
mod proto;

use args::Args;
use log::{error};

fn main() -> Result<()> {
    let cmdline = Args::parse();
    let mut client = client::Client::new(cmdline);
    match client.start() {
        Ok(_) => {},
        Err(error) => {
            error!("Execution failed.");
            error!("{}.", error);
        },
    };
    Ok(())
}

use anyhow::{Result, bail};
use clap_stdin::FileOrStdin;

use std::io::{self, Read, Write, BufRead};
use std::time::Instant;
use std::net::TcpStream;
use std::cmp::min;

use log::{LevelFilter, error, set_logger, set_max_level};
use log::{debug, info};

use crate::utils;
use crate::logger;
use crate::args;
use crate::globals;
use crate::proto::ProtoResponseStatus;
use crate::stream::TcpStreamExt;

const LOGGER: logger::Logger = logger::Logger; 

pub struct Client {
    args: args::Args,
}

impl Client {
    pub fn new(args: args::Args) -> Self {
        Client {
            args,
        }
    }

    pub fn start(&mut self) -> Result<()> {
        let level = match self.args.log_level.as_str() {
            "info" => LevelFilter::Info,
            "warn" => LevelFilter::Warn,
            "error" => LevelFilter::Error,
            "debug" => LevelFilter::Debug,
            "trace" => LevelFilter::Trace,
            _ => LevelFilter::Info
        };

        set_logger(&LOGGER).map(|()| set_max_level(level)).unwrap();

        debug!("Running \"duhashtcli\" version {}.", globals::VERSION);

        let now = Instant::now();

        let response = match &self.args.command {
            args::Commands::QueryFile { hash_file } => self.query_file(hash_file.to_owned()),
            args::Commands::QueryStdin { stdin } => self.query_stdin(stdin.to_owned()),
            args::Commands::UpdateFile { hash_file } => self.update_file(hash_file.to_owned()),
            args::Commands::UpdateStdin { stdin } => self.update_stdin(stdin.to_owned()),
        };

        match response {
            Ok(_) => {},
            Err(error) => error!("Command failed with error \"{}\".", error),
        };

        let elapsed = now.elapsed();
        debug!("Total time taken: {:.2?}.", elapsed);

        Ok(())
    }

    fn query_file(&self, hash_file: String) -> Result<()> {

        let mut hashes: Vec<(u64, u64)> = vec![];
        if let Ok(mut lines) = utils::read_lines(&hash_file) {
            utils::parse_newline_hashes(&mut lines, &mut hashes)?;
        }

        self.query(&hashes)?;

        Ok(())
    }

    fn query_stdin(&self, stdin: FileOrStdin) -> Result<()> {
        let mut lines = io::BufReader::new(stdin.into_reader()?).lines();
        let mut hashes: Vec<(u64, u64)> = vec![];

        utils::parse_newline_hashes(&mut lines, &mut hashes)?;

        self.query(&hashes)?;

        Ok(())
    }

    fn update_file(&self, hash_file: String) -> Result<()> {

        utils::banner();

        let mut hashes: Vec<(u64, u64)> = vec![];
        if let Ok(mut lines) = utils::read_lines(&hash_file) {
            utils::parse_newline_hashes(&mut lines, &mut hashes)?;
        }

        self.update(&hashes)?;

        Ok(())
    }

    fn update_stdin(&self, stdin: FileOrStdin) -> Result<()> {

        utils::banner();

        let mut lines = io::BufReader::new(stdin.into_reader()?).lines();
        let mut hashes: Vec<(u64, u64)> = vec![];

        utils::parse_newline_hashes(&mut lines, &mut hashes)?;

        self.update(&hashes)?;

        Ok(())
    }

    fn query(&self, hashes: &Vec<(u64, u64)>) -> Result<()> {
        let mut stream = TcpStream::connect(self.get_address())?;

        let hash_amount = hashes.len();
        let query_amount = (f64::from(hash_amount as u32) / f64::from(globals::QUERY_HASH_RATE))
            .ceil() as u32;

        for i in 0..query_amount {
            let mut query: Vec<u8> = vec![];
            //
            // Do like a slinding window thingy
            // To craft queries with the rate
            //
            let window_start = (globals::QUERY_HASH_RATE as u32 * i) as usize;
            let window_end = min(window_start + globals::QUERY_HASH_RATE as usize - 1, hash_amount - 1);

            // Push protocol version 1 & query command
            query.extend_from_slice(b"1q");
            // Push the hash length 
            query.extend_from_slice(&((window_end - window_start + 1) as u16).to_be_bytes());

            for j in window_start..(window_end + 1) {
                query.extend_from_slice(&(hashes[j].0).to_be_bytes());
                query.extend_from_slice(&(hashes[j].1).to_be_bytes());
            }

            stream.write_all(&query)?;

            //
            // Handle response status
            //
            match ProtoResponseStatus::from(stream.read_u8().unwrap_or_else(|_| 0)) {
                ProtoResponseStatus::Success => {},
                ProtoResponseStatus::Error => {
                    let mut error: String = Default::default();
                    stream.read_to_string(&mut error)?;
                    bail!(error);
                },
                ProtoResponseStatus::Unknown => {
                    bail!(globals::ERROR_INVALID_QUERY_RESULT);
                },
            };

            let mut results: Vec<u8> = vec![0; window_end - window_start + 1];
            stream.read_exact(&mut results)?;

            for (result_pos, result_val) in results.iter().enumerate() {
                match result_val {
                    0 => utils::print_hash(hashes[window_start + result_pos]),
                    1 => {}, // We ignore ones that were found
                    _ => bail!(globals::ERROR_INVALID_QUERY_RESULT),
                }
            }
        }

        // Send exit 
        stream.write_all(b"1e")?;
        Ok(())
    }

    fn update(&self, hashes: &Vec<(u64, u64)>) -> Result<()> {
        let mut stream = TcpStream::connect(self.get_address())?;

        let hash_amount = hashes.len();
        let update_amount = (f64::from(hash_amount as u32) / f64::from(globals::QUERY_HASH_RATE))
            .ceil() as u32;

        info!("Got total of {} MD5 hashes.", hash_amount);
        
        let mut total_new_hashes = 0;

        for i in 0..update_amount {
            let mut update: Vec<u8> = vec![];
            //
            // Do like a slinding window thingy
            // To craft update messages with the rate
            //
            let window_start = (globals::UPDATE_HASH_RATE as u32 * i) as usize;
            let window_end = min(window_start + globals::UPDATE_HASH_RATE as usize - 1, hash_amount - 1);

            // Push protocol version 1 & update command 
            update.extend_from_slice(b"1u");
            // Push the hash length 
            update.extend_from_slice(&((window_end - window_start + 1) as u16).to_be_bytes());

            for j in window_start..(window_end + 1) {
                update.extend_from_slice(&(hashes[j].0).to_be_bytes());
                update.extend_from_slice(&(hashes[j].1).to_be_bytes());
            }

            stream.write_all(&update)?;

            //
            // Handle response status
            //
            match ProtoResponseStatus::from(stream.read_u8().unwrap_or_else(|_| 0)) {
                ProtoResponseStatus::Success => {
                    total_new_hashes += stream.read_u16()?;
                },
                ProtoResponseStatus::Error => {
                    let mut error: String = Default::default();
                    stream.read_to_string(&mut error)?;
                    bail!(error);
                },
                ProtoResponseStatus::Unknown => {
                    bail!(globals::ERROR_INVALID_QUERY_RESULT);
                },
            };
        }

        info!("Added {} new hashes.", total_new_hashes);
        info!("Already existing hashes were not added.");

        // Send exit 
        stream.write_all(b"1e")?;

        info!("Closed connection.");

        Ok(())
    }

    fn get_address(&self) -> String {
        format!("{}:{}", self.args.host, self.args.port)
    }
}

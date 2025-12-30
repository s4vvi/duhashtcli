use std::fs::File;
use std::io::{self, BufRead, BufReader, Lines, Read};
use std::path::Path;
use anyhow::{Result, bail};

use crate::globals;

pub fn banner() {
    println!("{}\n", globals::BANNER);
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

pub fn parse_newline_hashes(
    lines: &mut Lines<BufReader<impl Read>>,
    hashes: &mut Vec<(u64, u64)>,
) -> Result<()> {
    for line in lines.map_while(Result::ok) {
        if line.len() != globals::MD5_SIZE {
            bail!("Got invalid hash, size > {} bytes", globals::MD5_SIZE);
        }

        let n1 = match u64::from_str_radix(&line[..16], 16) {
            Ok(n) => n,
            Err(_) => bail!("Failed to parse \"{}\" as pair u64", line),
        };
        let n2 = match u64::from_str_radix(&line[16..], 16) {
            Ok(n) => n,
            Err(_) => bail!("Failed to parse \"{}\" as pair u64", line),
        };

        hashes.push((n1, n2));
    }

    Ok(())
}

pub fn print_hash(u64_pair: (u64, u64)) {
    println!(
        "{:016X}{:016X}",
        u64_pair.0,
        u64_pair.1,
    );
}

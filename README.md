# duhashtcli

Tool for querying https://github.com/s4vvi/duhashtsrv. Rust rewrite of https://github.com/rjhansen/nsrllookup.

Build:
```bash
cargo build
```

Usage:
```
Duhashtcli usage...

Usage: duhashtcli [OPTIONS] <COMMAND>

Commands:
  query-file    
  query-stdin   
  update-file   
  update-stdin  
  help          Print this message or the help of the given subcommand(s)

Options:
      --host <HOST>            Host to connect to [default: 127.0.0.1]
      --port <PORT>            Port to connect to [default: 1337]
      --log-level <LOG_LEVEL>  The log level to use [default: info] [possible values: info, warn, error, debug, trace]
  -h, --help                   Print help
  -V, --version                Print version
```

Examples:
```bash
# Query hashes, returns the misses
duhashtcli --host 127.0.0.1 --port 1337 query-file --hash-file hashes.txt
cat hashes.txt | duhashtcli --host 127.0.0.1 --port 1337 query-stdin
# Update hashes
duhashtcli --host 127.0.0.1 --port 1337 update-file --hash-file hashes.txt
cat hashes.txt | duhashtcli --host 127.0.0.1 --port 1337 update-stdin
```

pub const VERSION: &str = "0.1.0";
pub const LOG_LEVELS: [&str; 5] = ["info", "warn", "error", "debug", "trace"];
pub const BANNER: &str = r#"
     __     __            __   __      __ 
 ___/ /_ __/ /  ___ ____ / /  / /_____/ /_
/ _  / // / _ \/ _ `(_-</ _ \/ __/ __/ / / 
\_,_/\_,_/_//_/\_,_/___/_//_/\__/\__/_/_/
"#;
pub const MD5_SIZE: usize = 32;
pub const QUERY_HASH_RATE: u16 = 4096;
pub const UPDATE_HASH_RATE: u16 = 4096;
pub const ERROR_INVALID_QUERY_RESULT: &str = "ERROR_INVALID_QUERY_RESULT";

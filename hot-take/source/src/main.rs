// SPDX-License-Identifier: Apache-2.0  
//! Host Object Triage - Triage, Acquire, Key indicators, Exploitability (HOT-TAKE) is a tool designed by radnerd-42
//! providing automated triage, mapping out metadata for core files and directories, including creation, access and
//! modification times, paths, hashes, magic bytes, etc., and outputting the data to the terminal, or to files for 
//! use with other tools. 
//! For comments, questions, critiques, or issues, refer to https://github.com/radnerd-42

use clap::Parser;
use std::path::{Path, PathBuf};
use std::process;
mod collectors;
mod output;

/// Terminal flags for experience customization
#[derive(Parser, Debug)]
#[command(version, about, long_about = "***Host Overview Tool - Triage, Alert, Known baseline, Everything (HOT TAKE)***\nA triage tool designed to walk directories, identify metadata, and provide human-readable and json formatted outputs for review and futher processing.")]
struct Args {
    /// Path to triage. Can be a directory for recursive traige, or a single file for metadata acquisition
    #[arg(short, long, help = "Path to file or directory for triage")]
    infile: String,
    ///Path to create output data file, do not include file extension, used with outtype
    #[arg(short = 'o', long = "outfile", help = "Path to create a file for the output. Include extension (.json or .csv).")]
    outfile: String,
    /// Output to the terminal
    #[arg(short, long, help = "Output the metadata for the provided file or directory to the terminal. WARNING: This could be excessive depending on your provided directory.")]
    verbose: bool,
    /// Run typical *nix directories by default
    #[arg(short = 'D', long = "Default", help = "***NOT IN USE*** Triage default directories for basic triage and baselining (must run with sudo). Included directories: /tmp, /var/tmp, /dev/shm, /var/www, /etc/passwd, /etc/shadow, /etc/group, ~/.ssh/authorized_keys, /etc/sudoers, /var/log, /etc/ssh/sshd_config, /etc/cron*, /var/spool/cron/, /proc", default_value_t = true, action = clap::ArgAction::SetFalse)]
    default: bool,
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let triage_file_path = Path::new(&args.infile);
    let output_file_path = Path::new(&args.outfile);
    let output_file_type = output::get_type(output_file_path.to_str().expect("path is valid UTF-8"));

    let mut results: Vec<output::FileTri> = Vec::new();

    let dir_con: Vec<PathBuf> = if triage_file_path.is_dir() {
        collectors::files::walkdir(triage_file_path)?
    } else {
        vec![triage_file_path.to_path_buf()]
    };
    
    for path in &dir_con {
        let _tri = match collectors::files::file_triage(path) {
            Ok(t) => t,
            Err(_) => continue, // ENXIO, permission denied, etc.
        };
        let tri = collectors::files::file_triage(path)?;
        if args.verbose {
            println!("{:?}", path);
            println!("{:#?}", tri);
        };
        results.push(tri);
    }

    if output_file_type == ".json" {
        let _ = output::json_output(&results, output_file_path);
    } else if output_file_type == ".csv" {
        output::csv_output(&results, output_file_path)?;
    } else {
        println!("Issue with provided output file type. Please request either 'csv' or 'json'.");
        process::exit(1);
    };

    Ok(println!("Reviewed {}, and saved results to {}.", triage_file_path.display(), output_file_path.display()))
}

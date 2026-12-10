// SPDX-License-Identifier: Apache-2.0   
//! This is a module to provide outputs for radnerd-42's HOT-TAKE tool. Outputs provided using structs for organization
//! and export to CSV, JSON, and other types.
//! For comments, questions, critiques, or issues, refer to https://github.com/radnerd-42                                  

use csv::WriterBuilder;
use serde::Serialize;
use serde_derive::Serialize;
use serde_json;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::error::Error;

/// A single file's metadata, serializable to JSON.
#[derive(Debug, Serialize)]
pub struct FileTri {
    pub file: String,
    pub size: u64,
    pub permissions: String,
    pub cr_time: String,
    pub acc_time: String,
    pub mod_time: String,
    pub file_hash: String,
    pub magic_bytes: String,
}

/// Output to json format based on user input

pub fn json_output<T: Serialize>(input_data: &T, output_file: &Path) -> std::io::Result<()> {
    let json_file = File::create(format!("{}", output_file.display()))?;
    let mut writer = BufWriter::new(json_file);

    serde_json::to_writer(&mut writer, input_data)?;

    let _ = writer.flush();
    Ok(())
}

/// Output to csv format based on user input

pub fn csv_output(data: &[FileTri], output_file: &Path) -> Result<(), Box<dyn Error>> {
    let out_path = format!("{}", output_file.display());
    let mut writer = WriterBuilder::new().from_path(&out_path)?;
    for row in data {
        writer.serialize(row)?;
    }

    let _ = writer.flush()?;
    Ok(())
}

/// Identify file type from user input file name with type included

pub fn get_type(file_name: &str) -> &str {
    match file_name.rfind('.') {
        Some(pos) => &file_name[pos..],
        None => ".json",
    }
}

use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use anyhow::Result;
use raphtory::prelude::Graph;
use regex::Regex;
use tracing::error;
use tracing::log::info;

use storage::store::internal_store::Storage;

pub fn load_from_path(directory: &str) -> Result<Storage> {
    let path = Path::new(directory);

    let mut store = Storage::new();

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries {
            if let Ok(entry) = entry {
                // Get the path of the entry
                let path = entry.path();
                // Check if the path is a file
                if path.is_file() {
                    // Convert the path to a string if possible and print it
                    if let Some(name) = path.clone().file_name() {
                        if let Some(name_str) = name.to_str() {
                            match Graph::load_from_file(path, false) {
                                Ok(g) => {
                                    store.store.insert(name_str.to_string(), g);
                                }
                                Err(e) => {
                                    error!("Error loading graph: {}", e);
                                }
                            };
                        }
                    }
                }
            }
        }
    } else {
        info!("Could not read directory: {}", path.display());
    }

    Ok(store)
}

pub fn write_env_var(key: &str, value: &str, file_path: &Path) -> Result<()> {
    let data = fs::read_to_string(file_path)?;
    let mut lines: Vec<String> = data.lines().map(String::from).collect();
    let mut found = false;

    // Regex to find the existing line containing the key
    let regex_string = format!(r"^\s*{}\s*=", regex::escape(key));
    let regex = Regex::new(&regex_string)?;

    for line in &mut lines {
        if regex.is_match(line) {
            *line = format!("{}=\"{}\"", key, value); // Replace the existing line
            found = true;
            break;
        }
    }

    if !found {
        lines.push(format!("{}=\"{}\"", key, value)); // Add the new variable if not found
    }

    // Write everything back to the file
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(file_path)?;

    for line in lines {
        writeln!(file, "{}", line)?;
    }

    Ok(())
}
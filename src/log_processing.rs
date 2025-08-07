use crate::config::Config;
use log::error;
use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;

pub(crate) fn make_log_list(cfg: &Config) -> std::io::Result<HashMap<String, Vec<PathBuf>>> {
    let mut log_files: HashMap<String, Vec<PathBuf>> = HashMap::with_capacity(cfg.paths.len());

    for parent_path in cfg.paths.iter() {
        match read_directory(parent_path.as_str()) {
            Ok(files) => {
                log_files.insert(parent_path.clone(), files);
            }
            Err(e) => {
                error!("Error reading directory: {}", e)
            }
        }
    }

    Ok(log_files)
}

pub(crate) fn read_log_file(path: &PathBuf) -> std::io::Result<String> {
    use bzip2::read::BzDecoder;
    use flate2::read::GzDecoder;
    use std::io::{BufReader, Read};
    use xz2::read::XzDecoder;

    let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    let file = File::open(path)?;

    if filename.ends_with(".gz") || filename.ends_with(".log.gz") {
        let decoder = GzDecoder::new(file);
        let mut content = String::new();
        let mut reader = BufReader::new(decoder);
        reader.read_to_string(&mut content)?;
        Ok(content)
    } else if filename.ends_with(".bz2") || filename.ends_with(".log.bz2") {
        let decoder = BzDecoder::new(file);
        let mut content = String::new();
        let mut reader = BufReader::new(decoder);
        reader.read_to_string(&mut content)?;
        Ok(content)
    } else if filename.ends_with(".xz") || filename.ends_with(".log.xz") {
        let decoder = XzDecoder::new(file);
        let mut content = String::new();
        let mut reader = BufReader::new(decoder);
        reader.read_to_string(&mut content)?;
        Ok(content)
    } else {
        std::fs::read_to_string(path)
    }
}

pub(crate) fn get_file_info(path: &PathBuf) -> (String, &'static str) {
    let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    let size_info = match std::fs::metadata(path) {
        Ok(metadata) => {
            let size = metadata.len();
            if size > 1024 * 1024 {
                format!("{:.1} MB", size as f64 / 1024.0 / 1024.0)
            } else {
                format!("{:.1} KB", size as f64 / 1024.0)
            }
        }
        Err(_) => "?? size".to_string(),
    };

    if filename.ends_with(".gz")
        || filename.ends_with(".bz2")
        || filename.ends_with(".xz")
        || filename.ends_with(".zip")
    {
        (format!("{} (compressed)", size_info), "file-compressed")
    } else if filename.contains(".log.")
        && (filename.contains("-")
            || filename.contains("_")
            || filename.chars().any(|c| c.is_ascii_digit()))
    {
        (format!("{} (rotated)", size_info), "file-old")
    } else {
        (size_info, "")
    }
}

fn read_directory(path_str: &str) -> std::io::Result<Vec<PathBuf>> {
    use std::fs::read_dir;

    let path = PathBuf::from(path_str);
    let entries = read_dir(path)?;
    let mut log_files = vec![];

    for entry in entries {
        let entry_path = entry?.path();
        if entry_path.is_file() {
            if let Some(filename) = entry_path.clone().file_name().and_then(|n| n.to_str()) {
                if is_log_file(filename) {
                    log_files.push(entry_path);
                }
            }
        }
    }
    Ok(log_files)
}

fn is_log_file(filename: &str) -> bool {
    let filename_l = filename.to_lowercase();

    if filename_l.contains("log") {
        return true;
    }

    if filename_l.ends_with(".gz") || filename_l.ends_with(".bz2") || filename_l.ends_with(".xz") {
        return true;
    }

    false
}
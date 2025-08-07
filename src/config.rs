use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub username: String,
    pub password_hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Config {
    pub paths: Vec<String>,
    pub users: Vec<User>,
}

pub(crate) fn add_paths_to_cfg_file(
    cfg_path: &PathBuf,
    config: &mut Config,
    add_paths: Vec<String>,
) -> std::io::Result<()> {
    for path in add_paths {
        if !config.paths.contains(&path) {
            config.paths.push(path);
        }
    }
    Ok(write_cfg_file(cfg_path, config)?)
}

pub(crate) fn del_paths_from_cfg_file(
    cfg_path: &PathBuf,
    config: &mut Config,
    del_paths: Vec<String>,
) -> std::io::Result<()> {
    for path in del_paths {
        config.paths.retain(|p| p != &path);
    }
    Ok(write_cfg_file(cfg_path, config)?)
}

pub(crate) fn create_config_if_not_exists(path_str: &str) -> std::io::Result<(PathBuf, Config)> {
    let path = PathBuf::from(path_str);
    if !path.exists() {
        let default_config = Config::default();
        write_cfg_file(&path, &default_config)?;
        Ok((path, default_config))
    } else {
        let config = read_cfg_file(&path)?;
        Ok((path, config))
    }
}

pub(crate) fn read_cfg_file(path: &PathBuf) -> std::io::Result<Config> {
    let file = File::open(path)?;
    let config: Config = serde_json::from_reader(file).unwrap_or_default();
    Ok(config)
}

pub(crate) fn write_cfg_file(path: &PathBuf, cfg: &Config) -> std::io::Result<()> {
    let file = File::create(path)?;
    Ok(serde_json::to_writer_pretty(file, cfg)?)
}

pub(crate) fn create_user(username: String, password: &str) -> std::io::Result<User> {
    use bcrypt::{hash, DEFAULT_COST};

    let password_hash = hash(password, DEFAULT_COST).expect("Failed to hash password");
    let user = User {
        username,
        password_hash,
    };
    Ok(user)
}

use clap::Parser;

mod auth;
mod config;
mod log_processing;
mod logger;
mod server;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, value_delimiter = ',', help = "Add path to watch")]
    add_path: Vec<String>,

    #[arg(short, long, value_delimiter = ',', help = "Delete path to watch")]
    del_path: Vec<String>,

    #[arg(short = 'u', long, help = "Add user for web-server")]
    user: String,

    #[arg(short = 'p', long, help = "Add password for user web-server")]
    password: String,

    #[arg(short = 'w', long, default_value_t = false, help = "Run with web-server")]
    web_server: bool,

    #[arg(long, default_value_t = 8080, help = "Port to run web-server on")]
    port: u16,

    #[arg(short, long, default_value = "logshare.cfg", help = "Config file path")]
    cfg: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    logger::init_logger().expect("Logger was not initialized!");

    let args = Args::parse();
    let port = args.port;
    let config_path = args.cfg.clone();
    let add_paths = args.add_path;
    let del_paths = args.del_path;

    let (cfg_path, mut config) = config::create_config_if_not_exists(config_path.as_str())?;

    if !add_paths.is_empty() {
        config::add_paths_to_cfg_file(&cfg_path, &mut config, add_paths)?
    }

    if !del_paths.is_empty() {
        config::del_paths_from_cfg_file(&cfg_path, &mut config, del_paths)?
    }

    if !args.user.is_empty() && !args.password.is_empty() {
        let user = config::create_user(args.user, args.password.as_str())?;
        config.users.push(user);
        config::write_cfg_file(&cfg_path, &config)?;
    }

    let log_map = log_processing::make_log_list(&config)?;

    server::start_server(port, config, log_map)
        .await
        .expect("Error starting server");

    Ok(())
}
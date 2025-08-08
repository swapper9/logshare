use clap::Parser;

mod auth;
mod config;
mod log_processing;
mod logger;
mod server;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, arg_required_else_help = true)]
struct Args {
    #[arg(short, long, value_delimiter = ',', help = "Add path to watch")]
    add_paths: Option<Vec<String>>,

    #[arg(short, long, value_delimiter = ',', help = "Delete path to watch")]
    del_paths: Option<Vec<String>>,

    #[arg(short = 'u', long, requires = "password", help = "Add user for web-server")]
    username: Option<String>,

    #[arg(
        short = 'p',
        long,
        requires = "username",
        help = "Add password for user web-server"
    )]
    password: Option<String>,

    #[arg(short = 'w', long, default_value_t = false, help = "Run web-server")]
    web_server: bool,

    #[arg(long, help = "Address to run web-server on")]
    address: Option<String>,

    #[arg(long, help = "Port to run web-server on")]
    port: Option<u16>,

    #[arg(short, long, default_value = "logshare.cfg", help = "Config file path")]
    cfg: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    logger::init_logger().expect("Logger was not initialized!");

    let args = Args::parse();

    let (cfg_path, mut config) = config::create_config_if_not_exists(args.cfg.as_str())?;

    if let Some(add_paths) = args.add_paths {
        config::add_paths_to_cfg_file(&mut config, add_paths)?
    }

    if let Some(del_paths) = args.del_paths {
        config::del_paths_from_cfg_file(&mut config, del_paths)?
    }

    if let (Some(username), Some(password)) = (args.username, args.password) {
        let user = config::create_user(username, password.as_str())?;
        if !config.users.contains(&user) {
            config.users.push(user);
        }
    }

    if let (Some(address), Some(port)) = (args.address, args.port) {
        config.server_address = address;
        config.server_port = port;
    }

    config::write_cfg_file(&cfg_path, &config)?;

    let log_map = log_processing::make_log_list(&config)?;

    if args.web_server {
        server::start_server(config, log_map)
            .await
            .expect("Error starting server");
    }

    Ok(())
}

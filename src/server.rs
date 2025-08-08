use crate::config::Config;
use crate::{auth, log_processing};
use actix_web::web::Data;
use actix_web::{
    get,
    web::{self},
    App, Error, HttpResponse, HttpServer, Result,
};
use actix_web_httpauth::middleware::HttpAuthentication;
use log::info;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::time::interval;

type LogMap = Arc<RwLock<HashMap<String, Vec<PathBuf>>>>;

#[derive(Deserialize)]
struct LogQuery {
    path: String,
}

pub(crate) async fn start_server(
    config: Config,
    initial_log_map: HashMap<String, Vec<PathBuf>>,
) -> Result<(), Error> {
    let log_map_data = Arc::new(RwLock::new(initial_log_map));
    let config_data = Arc::new(config.clone());
    let log_map_bg = log_map_data.clone();
    let config_data_bg = config_data.clone();
    let address = config.server_address;
    let port = config.server_port;
    
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            update_log_map(&log_map_bg, &config_data).await;
        }
    });

    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(log_map_data.clone()))
            .app_data(Data::new(config_data_bg.clone()))
            .wrap(HttpAuthentication::basic(auth::basic_auth_validator))
            .service(index)
            .service(get_log_content)
            .service(refresh_logs)
    })
    .bind(format!("{address}:{port}"))?
    .run()
    .await?;
    info!("Server started on {address}:{port}");
    Ok(())
}

#[get("/")]
async fn index(log_map: Data<LogMap>) -> HttpResponse {
    let log_map = log_map.read().unwrap();
    let mut html = String::from(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <meta charset="UTF-8">
            <title>LogShare</title>
            <style>
                body { font-family: Arial, sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; }
                .header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; }
                .refresh-btn { border: none; padding: 8px 16px; border-radius: 4px; cursor: pointer; text-decoration: none; }
                .refresh-btn:hover { background: #0056b3; }
                .last-updated { color: #666; font-size: 0.9em; }
                .log-section { margin-bottom: 20px; border: 1px solid #ddd; padding: 15px; }
                .log-section h3 { margin-top: 0; color: #333; }
                .log-list { list-style-type: none; padding: 0; }
                .log-item { margin-bottom: 5px; }
                .log-link { text-decoration: none; color: #0066cc; padding: 5px 10px; border: 1px solid #ddd; display: inline-block; border-radius: 3px; }
                .log-link:hover { background-color: #f0f0f0; }
                .file-info { font-size: 0.8em; color: #666; margin-left: 10px; }
                .file-compressed { color: #009900; font-weight: bold; }
                .file-old { color: #999999; }
            </style>
            <script>
                setTimeout(function(){ location.reload(); }, 60000);

                function refreshLogs() {
                    fetch('/refresh')
                        .then(() => location.reload())
                        .catch(err => console.error('Error refreshing logs:', err));
                }
            </script>
        </head>
        <body>
            <div class="header">
                <h1>LogShare</h1>
                <div>
                    <button onclick="refreshLogs()" class="refresh-btn">🔄 Refresh</button>
                    <div class="last-updated">Auto-refresh: 60s</div>
                </div>
            </div>
            <h2>Available logs</h2>
        "#,
    );

    for (path, log_files) in log_map.iter() {
        html.push_str(&format!(
            "<div class=\"log-section\"><h3>{} [{}]</h3>",
            path,
            log_files.len()
        ));

        if log_files.is_empty() {
            html.push_str("<p>Log files not found</p>");
        } else {
            html.push_str("<ul class=\"log-list\">");
            for log_file in log_files {
                if let Some(file_name) = log_file.file_name().and_then(|n| n.to_str()) {
                    let path_string = log_file.to_string_lossy().to_string();
                    let encoded_path = urlencoding::encode(&path_string);

                    let (file_info, css_class) = log_processing::get_file_info(log_file);

                    html.push_str(&format!(
                        "<li class=\"log-item\">
                            <a href=\"/log?path={}\" class=\"log-link\">{}</a>
                            <span class=\"file-info {}\">{}</span>
                        </li>",
                        encoded_path, file_name, css_class, file_info
                    ));
                }
            }
            html.push_str("</ul>");
        }
        html.push_str("</div>");
    }
    html.push_str("</body></html>");

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html)
}

#[get("/refresh")]
async fn refresh_logs(log_map: Data<LogMap>, config: Data<Config>) -> HttpResponse {
    update_log_map(&log_map, &config).await;
    HttpResponse::Ok().json("Logs refreshed")
}

#[get("/log")]
async fn get_log_content(query: web::Query<LogQuery>) -> Result<HttpResponse, Error> {
    let path = PathBuf::from(&query.path);

    if !path.exists() || !path.is_file() {
        return Ok(HttpResponse::NotFound()
            .content_type("text/plain; charset=utf-8")
            .body("File not found"));
    }

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("log.txt");

    let content = match log_processing::read_log_file(&path) {
        Ok(content) => content,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError()
                .content_type("text/plain; charset=utf-8")
                .body(format!("Error reading file: {}", e)));
        }
    };

    Ok(HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .append_header((
            "Content-Disposition",
            format!("inline; filename=\"{}\"", filename),
        ))
        .body(content))
}

async fn update_log_map(log_map: &LogMap, config: &Config) {
    match log_processing::make_log_list(&config) {
        Ok(new_log_map) => {
            let mut map = log_map.write().unwrap();
            *map = new_log_map;
        }
        Err(e) => {
            log::error!("Error updating log map: {}", e);
        }
    }
}

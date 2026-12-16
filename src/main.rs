use std::{time::{Duration, Instant}};
use reqwest::Client;
use serde::Deserialize;

const CHECK_INTERVAL : u64 = 10;
const TIMEOUT : u64 = 8;

#[derive(Clone)]
#[derive(Deserialize)]
struct Monitor {
    name : String,
    url: String,
}
#[derive(Deserialize)]
struct Config {
    monitors : Vec<Monitor>
}

enum Status {
    Up(u16, u128),
    Down(String),
    Unreachable(String),
    ServerError(String),
    Unknown(String),
}

#[tokio::main]
async fn main() {

    let monitors = std::fs::read_to_string("monitors.toml").expect("Read config error");
    let config: Config = toml::from_str(&monitors).expect("Converstion error");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(TIMEOUT))
        .build()
        .expect("Impossible de créer le client HTTP");

    loop {
        for monitor in &config.monitors {
            let client_clone = client.clone();
            let monitor_clone = monitor.clone();
            tokio::spawn(run(monitor_clone, client_clone));
        }
        tokio::time::sleep(Duration::from_secs(CHECK_INTERVAL)).await;
        println!("------------")
    }
       
}

async fn check(monitor: &Monitor, client: &Client) -> Status {
    let start_time = Instant::now();
    let res = client.get(&monitor.url).send().await;
    let duration = start_time.elapsed().as_millis();
    match res {
        Ok(response) => {
            let status_code = response.status().as_u16();
            match status_code {
                200..=299 | 401 => Status::Up(status_code, duration),
                404 => Status::Down(format!("code {}", status_code)),
                500..=599 => Status::ServerError(format!("code {}", status_code)),
                _ => Status::Unknown(format!("Autre - code {}", status_code)),
            }
        }
        Err(e) => Status::Unreachable(format!("Raté : {} - {}", e, duration)),
    }
}

async fn run(monitor : Monitor, client: Client) {
    let status = check(&monitor, &client).await;
    
    match status {
        Status::Up(401, ms) => println!("🟠 {} - 401 OK, authentification requise ({}ms)", monitor.name, ms),
        Status::Up(code, ms) =>println!("🟢 {} - {} OK ({}ms)", monitor.name, code, ms),
        Status::Down(code) => println!("🔴 Introuvalble {} - {}", monitor.name, code),
        Status::ServerError(code)=> println!("🔴 Erreur serveur {} - {}", monitor.name, code),
        Status::Unknown(code) =>println!("Autre {} - {}", monitor.name, code),
        Status::Unreachable(code)=>println!("Raté : {} - {}", monitor.name, code),
    }
}

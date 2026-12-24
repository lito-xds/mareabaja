use discord_rich_presence::{
    activity::{Activity, Assets, Party, Timestamps},
    DiscordIpc, DiscordIpcClient,
};
use serde::Deserialize;
use std::sync::Mutex;
use tauri::State;

// ID de la aplicación de Discord (Rich Presence)
const CLIENT_ID: &str = "1582866905734320292";

struct Rpc(Mutex<Option<DiscordIpcClient>>);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Presence {
    details: Option<String>,
    state: Option<String>,
    start_timestamp: Option<f64>,
    party_size: Option<i32>,
    party_max: Option<i32>,
}

fn send(client: &mut DiscordIpcClient, p: &Presence) -> Result<(), String> {
    let mut a = Activity::new();
    if let Some(d) = &p.details {
        a = a.details(d.as_str());
    }
    if let Some(s) = &p.state {
        a = a.state(s.as_str());
    }
    if let Some(t) = p.start_timestamp {
        a = a.timestamps(Timestamps::new().start((t / 1000.0) as i64));
    }
    if let (Some(s), Some(m)) = (p.party_size, p.party_max) {
        a = a.party(Party::new().size([s, m]));
    }
    a = a.assets(Assets::new().large_image("logo").large_text("Marea Baja"));
    client.set_activity(a).map_err(|e| e.to_string())
}

/// El juego llama a esto cada pocos segundos. Si Discord no está abierto, falla en silencio y reintenta después.
#[tauri::command]
fn set_presence(p: Presence, rpc: State<'_, Rpc>) -> Result<(), String> {
    let mut guard = rpc.0.lock().map_err(|e| e.to_string())?;
    if let Some(c) = guard.as_mut() {
        if send(c, &p).is_ok() {
            return Ok(());
        }
    }
    *guard = None;
    let mut c = DiscordIpcClient::new(CLIENT_ID);
    c.connect().map_err(|e| e.to_string())?;
    send(&mut c, &p)?;
    *guard = Some(c);
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Rpc(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![set_presence])
        .run(tauri::generate_context!())
        .expect("error al iniciar Marea Baja");
}

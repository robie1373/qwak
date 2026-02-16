use qwak_core::{get_core_message, Message, P2PClient, P2PServer, Peer, TailscaleClient};
use tauri::{Emitter, Manager};

#[tauri::command]
fn greet_core() -> String {
    get_core_message()
}

#[tauri::command]
async fn get_peers() -> Result<Vec<Peer>, String> {
    TailscaleClient::get_peers()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_p2p_message(target_ip: String, content: String) -> Result<(), String> {
    let msg = Message {
        sender: "Me".to_string(),
        content: qwak_core::MessageContent::Text(content),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    P2PClient::send_message(&target_ip, 9999, msg)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .setup(|app| {
            let handle = app.handle().clone();
            
            // Start P2P Server on port 9999
            tauri::async_runtime::spawn(async move {
                let server = P2PServer::new(9999);
                let res = server.start(move |msg| {
                    handle.emit("new-message", msg).unwrap();
                }).await;
                
                if let Err(e) = res {
                    log::error!("Failed to start P2P server: {}", e);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet_core,
            get_peers,
            send_p2p_message
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

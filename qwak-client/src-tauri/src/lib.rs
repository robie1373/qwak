use qwak_core::{get_core_message, Message, MessageContent, P2PClient, P2PServer, Peer, TailscaleClient, SignalMessage, AudioEngine, VideoCaptureEngine};
use tauri::Emitter;
use std::sync::{Arc, Mutex};
use lazy_static::lazy_static;
use webrtc::api::APIBuilder;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::ice_transport::ice_server::RTCIceServer;

// Wrapper to make non-Send types Send (UNSAFE but necessary for cpal::Stream in Mutex)
struct SendWrapper<T>(T);
unsafe impl<T> Send for SendWrapper<T> {}
unsafe impl<T> Sync for SendWrapper<T> {}

lazy_static! {
    static ref VOICE_MANAGER: Arc<Mutex<VoiceManager>> = Arc::new(Mutex::new(VoiceManager::default()));
}

#[derive(Default)]
struct VoiceManager {
    peer_connection: Option<Arc<RTCPeerConnection>>,
    audio_capture_stream: Option<SendWrapper<cpal::Stream>>,
    audio_playback_stream: Option<SendWrapper<cpal::Stream>>,
}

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
        content: MessageContent::Text(content),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    P2PClient::send_message(&target_ip, 9999, msg)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn start_voice_call(app: tauri::AppHandle, target_ip: String) -> Result<(), String> {
    let api = APIBuilder::new().build();
    let config = RTCConfiguration {
        ice_servers: vec![RTCIceServer {
            urls: vec!["stun:stun.l.google.com:19302".to_owned()],
            ..Default::default()
        }],
        ..Default::default()
    };
    
    let pc = Arc::new(api.new_peer_connection(config).await.map_err(|e| e.to_string())?);
    
    let app_handle_clone = app.clone();
    pc.on_data_channel(Box::new(move |dc| {
        let app_handle = app_handle_clone.clone();
        Box::pin(async move {
            let label = dc.label().to_string();
            dc.on_message(Box::new(move |msg| {
                if label == "screen-share" {
                    if msg.data.len() > 8 {
                        let width = u32::from_le_bytes(msg.data[0..4].try_into().unwrap());
                        let height = u32::from_le_bytes(msg.data[4..8].try_into().unwrap());
                        let frame = msg.data[8..].to_vec();
                        let _ = app_handle.emit("new-video-frame", (width, height, frame));
                    }
                }
                Box::pin(async {})
            }));
        })
    }));

    let dc = pc.create_data_channel("voice-pcm", Some(RTCDataChannelInit {
        ordered: Some(false),
        max_retransmits: Some(0),
        ..Default::default()
    })).await.map_err(|e| e.to_string())?;

    let (playback_stream, playback_tx) = AudioEngine::playback().map_err(|e| e.to_string())?;
    let playback_stream = SendWrapper(playback_stream);

    dc.on_message(Box::new(move |msg| {
        let pcm_data: Vec<f32> = msg.data.chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let _ = playback_tx.send(pcm_data);
        Box::pin(async {})
    }));

    let dc_clone = Arc::clone(&dc);
    let capture_stream = AudioEngine::capture(move |pcm| {
        let mut bytes = Vec::with_capacity(pcm.len() * 4);
        for sample in pcm {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        let dc = Arc::clone(&dc_clone);
        tokio::spawn(async move {
            let _ = dc.send(&bytes.into()).await;
        });
    }).map_err(|e| e.to_string())?;
    let capture_stream = SendWrapper(capture_stream);

    let offer = pc.create_offer(None).await.map_err(|e| e.to_string())?;
    pc.set_local_description(offer.clone()).await.map_err(|e| e.to_string())?;

    let signal = Message {
        sender: "Me".to_string(),
        content: MessageContent::Signal(SignalMessage {
            signal_type: "offer".to_string(),
            payload: offer.sdp,
        }),
        timestamp: 0,
    };
    P2PClient::send_message(&target_ip, 9999, signal).await.map_err(|e| e.to_string())?;

    let mut manager = VOICE_MANAGER.lock().unwrap();
    manager.peer_connection = Some(pc);
    manager.audio_capture_stream = Some(capture_stream);
    manager.audio_playback_stream = Some(playback_stream);

    Ok(())
}

#[tauri::command]
async fn accept_voice_call(app_handle: tauri::AppHandle, target_ip: String, offer_sdp: String) -> Result<(), String> {
    let api = APIBuilder::new().build();
    let config = RTCConfiguration::default();
    let pc = Arc::new(api.new_peer_connection(config).await.map_err(|e| e.to_string())?);

    let (playback_stream, playback_tx) = AudioEngine::playback().map_err(|e| e.to_string())?;
    let playback_stream = SendWrapper(playback_stream);

    let app_handle = app_handle.clone();
    pc.on_data_channel(Box::new(move |dc| {
        let playback_tx = playback_tx.clone();
        let app_handle = app_handle.clone();
        Box::pin(async move {
            let label = dc.label().to_string();
            dc.on_message(Box::new(move |msg| {
                if label == "voice-pcm" {
                    let pcm_data: Vec<f32> = msg.data.chunks_exact(4)
                        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
                        .collect();
                    let _ = playback_tx.send(pcm_data);
                } else if label == "screen-share" {
                    if msg.data.len() > 8 {
                        let width = u32::from_le_bytes(msg.data[0..4].try_into().unwrap());
                        let height = u32::from_le_bytes(msg.data[4..8].try_into().unwrap());
                        let frame = msg.data[8..].to_vec();
                        let _ = app_handle.emit("new-video-frame", (width, height, frame));
                    }
                }
                Box::pin(async {})
            }));
        })
    }));

    pc.set_remote_description(RTCSessionDescription::offer(offer_sdp).map_err(|e| e.to_string())?)
        .await.map_err(|e| e.to_string())?;

    let answer = pc.create_answer(None).await.map_err(|e| e.to_string())?;
    pc.set_local_description(answer.clone()).await.map_err(|e| e.to_string())?;

    let signal = Message {
        sender: "Me".to_string(),
        content: MessageContent::Signal(SignalMessage {
            signal_type: "answer".to_string(),
            payload: answer.sdp,
        }),
        timestamp: 0,
    };
    P2PClient::send_message(&target_ip, 9999, signal).await.map_err(|e| e.to_string())?;

    let mut manager = VOICE_MANAGER.lock().unwrap();
    manager.peer_connection = Some(pc);
    manager.audio_playback_stream = Some(playback_stream);

    Ok(())
}

#[tauri::command]
async fn handle_answer(answer_sdp: String) -> Result<(), String> {
    let pc = {
        let manager = VOICE_MANAGER.lock().unwrap();
        manager.peer_connection.clone()
    };
    
    if let Some(pc) = pc {
        pc.set_remote_description(RTCSessionDescription::answer(answer_sdp).map_err(|e| e.to_string())?)
            .await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn start_screen_share(_target_ip: String) -> Result<(), String> {
    let pc = {
        let manager = VOICE_MANAGER.lock().unwrap();
        manager.peer_connection.clone()
    };
    
    if let Some(pc) = pc {
        let dc = pc.create_data_channel("screen-share", Some(RTCDataChannelInit {
            ordered: Some(false),
            max_retransmits: Some(0),
            ..Default::default()
        })).await.map_err(|e| e.to_string())?;

        let dc_clone = Arc::clone(&dc);
        VideoCaptureEngine::capture_screen(move |frame, width, height| {
            let mut packet = Vec::with_capacity(8 + frame.len());
            packet.extend_from_slice(&width.to_le_bytes());
            packet.extend_from_slice(&height.to_le_bytes());
            packet.extend_from_slice(&frame);
            
            let dc = Arc::clone(&dc_clone);
            tokio::spawn(async move {
                let _ = dc.send(&packet.into()).await;
            });
        }).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .setup(|app| {
            let handle = app.handle().clone();
            
            tauri::async_runtime::spawn(async move {
                let server = P2PServer::new(9999);
                let _ = server.start(move |msg| {
                    match msg.content {
                        MessageContent::Text(_) => {
                            handle.emit("new-message", msg).unwrap();
                        }
                        MessageContent::Signal(sig) => {
                            log::info!("Received WebRTC signal: {}", sig.signal_type);
                            handle.emit("new-signal", (msg.sender, sig)).unwrap();
                        }
                    }
                }).await;
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet_core,
            get_peers,
            send_p2p_message,
            start_voice_call,
            accept_voice_call,
            handle_answer,
            start_screen_share
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

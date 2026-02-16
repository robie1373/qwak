use serde::{Deserialize, Serialize};
use anyhow::Result;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use std::process::Command;
use std::collections::HashMap;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Peer {
    pub name: String,
    pub ip: String,
    pub online: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub sender: String,
    pub content: MessageContent,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", content = "data")]
pub enum MessageContent {
    Text(String),
    Signal(SignalMessage),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SignalMessage {
    pub signal_type: String, 
    pub payload: String,
}

#[derive(Deserialize, Debug)]
struct TailscaleStatus {
    #[serde(rename = "Peer")]
    peers: Option<HashMap<String, TailscalePeer>>,
}

#[derive(Deserialize, Debug)]
struct TailscalePeer {
    #[serde(rename = "HostName")]
    host_name: String,
    #[serde(rename = "TailscaleIPs")]
    ips: Vec<String>,
    #[serde(rename = "Online")]
    online: bool,
}

pub fn get_core_message() -> String {
    "Hello from Qwak Core!".to_string()
}

pub struct TailscaleClient;

impl TailscaleClient {
    pub async fn get_peers() -> Result<Vec<Peer>> {
        let output = if cfg!(target_os = "windows") {
            Command::new("powershell")
                .args(["-Command", "tailscale status --json"])
                .output()?
        } else {
            Command::new("tailscale")
                .args(["status", "--json"])
                .output()?
        };

        if !output.status.success() {
            return Err(anyhow::anyhow!("Tailscale command failed: {}", String::from_utf8_lossy(&output.stderr)));
        }

        let status: TailscaleStatus = serde_json::from_slice(&output.stdout)?;
        
        let mut peers = Vec::new();
        if let Some(ts_peers) = status.peers {
            for (_, ts_peer) in ts_peers {
                if let Some(ip) = ts_peer.ips.first() {
                    peers.push(Peer {
                        name: ts_peer.host_name,
                        ip: ip.clone(),
                        online: ts_peer.online,
                    });
                }
            }
        }

        Ok(peers)
    }
}

pub struct P2PServer {
    port: u16,
}

impl P2PServer {
    pub fn new(port: u16) -> Self {
        Self { port }
    }

    pub async fn start<F>(self, on_message: F) -> Result<()>
    where
        F: Fn(Message) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", self.port)).await?;
        let on_message = Arc::new(on_message);

        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let on_msg = Arc::clone(&on_message);
                tokio::spawn(async move {
                    let mut buffer = [0; 65536];
                    if let Ok(n) = socket.read(&mut buffer).await {
                        if let Ok(msg) = serde_json::from_slice::<Message>(&buffer[..n]) {
                            on_msg(msg);
                        }
                    }
                });
            }
        });

        Ok(())
    }
}

pub struct P2PClient;

impl P2PClient {
    pub async fn send_message(target_ip: &str, port: u16, msg: Message) -> Result<()> {
        let mut stream = TcpStream::connect(format!("{}:{}", target_ip, port)).await?;
        let data = serde_json::to_vec(&msg)?;
        stream.write_all(&data).await?;
        Ok(())
    }
}

pub struct AudioEngine;

impl AudioEngine {
    pub fn capture<F>(on_audio: F) -> Result<cpal::Stream>
    where
        F: Fn(Vec<f32>) + Send + 'static,
    {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or_else(|| anyhow::anyhow!("No input device"))?;
        let config = device.default_input_config()?;

        let stream = device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &_| {
                on_audio(data.to_vec());
            },
            |err| log::error!("Audio capture error: {}", err),
            None
        )?;
        stream.play()?;
        Ok(stream)
    }

    pub fn playback() -> Result<(cpal::Stream, tokio::sync::mpsc::UnboundedSender<Vec<f32>>)> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or_else(|| anyhow::anyhow!("No output device"))?;
        let config = device.default_output_config()?;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<f32>>();

        let mut buffer = Vec::new();
        let stream = device.build_output_stream(
            &config.into(),
            move |data: &mut [f32], _: &_| {
                while buffer.len() < data.len() {
                    if let Ok(new_data) = rx.try_recv() {
                        buffer.extend(new_data);
                    } else {
                        break;
                    }
                }
                
                let consume = data.len().min(buffer.len());
                for (i, sample) in buffer.drain(..consume).enumerate() {
                    data[i] = sample;
                }
                for i in consume..data.len() {
                    data[i] = 0.0;
                }
            },
            |err| log::error!("Audio playback error: {}", err),
            None
        )?;
        stream.play()?;
        Ok((stream, tx))
    }
}

pub struct VideoCaptureEngine;

impl VideoCaptureEngine {
    #[cfg(target_os = "windows")]
    pub fn capture_screen<F>(on_frame: F) -> Result<()>
    where
        F: Fn(Vec<u8>, u32, u32) + Send + Sync + 'static,
    {
        use windows_capture::{
            capture::{GraphicsCaptureApiHandler, Context},
            graphics_capture_api::InternalCaptureControl,
            frame::Frame,
            monitor::Monitor,
            settings::{ColorFormat, CursorCaptureSettings, DrawBorderSettings, Settings, SecondaryWindowSettings, MinimumUpdateIntervalSettings, DirtyRegionSettings},
        };

        struct Handler<F> {
            on_frame: F,
        }

        impl<F> GraphicsCaptureApiHandler for Handler<F>
        where
            F: Fn(Vec<u8>, u32, u32) + Send + Sync + 'static,
        {
            type Flags = F;
            type Error = Box<dyn std::error::Error + Send + Sync>;

            fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
                Ok(Self { on_frame: ctx.flags })
            }

            fn on_frame_arrived(
                &mut self,
                frame: &mut Frame,
                _capture_control: InternalCaptureControl,
            ) -> Result<(), Self::Error> {
                let width = frame.width();
                let height = frame.height();
                let mut buffer = frame.buffer()?;
                (self.on_frame)(buffer.as_raw_buffer().to_vec(), width, height);
                Ok(())
            }

            fn on_closed(&mut self) -> Result<(), Self::Error> {
                Ok(())
            }
        }

        let settings = Settings::new(
            Monitor::primary()?,
            CursorCaptureSettings::Default,
            DrawBorderSettings::Default,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Rgba8,
            on_frame,
        );

        tokio::spawn(async move {
            let _ = Handler::<F>::start(settings);
        });

        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    pub fn capture_screen<F>(_on_frame: F) -> Result<()>
    where
        F: Fn(Vec<u8>, u32, u32) + Send + Sync + 'static,
    {
        log::warn!("Screen capture is only supported on Windows in this prototype.");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[test]
    fn test_message_serialization() {
        let msg = Message {
            sender: "Me".to_string(),
            content: MessageContent::Signal(SignalMessage {
                signal_type: "offer".to_string(),
                payload: "sdp-content".to_string(),
            }),
            timestamp: 12345,
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"Signal\""));
        assert!(json.contains("sdp-content"));
    }

    #[test]
    fn test_tailscale_json_parsing() {
        let json = r#"{
            "Peer": {
                "node1": {
                    "HostName": "Alpha",
                    "TailscaleIPs": ["100.64.0.1"],
                    "Online": true
                }
            }
        }"#;
        let status: TailscaleStatus = serde_json::from_str(json).unwrap();
        let peers = status.peers.unwrap();
        assert_eq!(peers.len(), 1);
        let peer = peers.get("node1").unwrap();
        assert_eq!(peer.host_name, "Alpha");
        assert!(peer.online);
    }

    #[tokio::test]
    async fn test_get_peers_real() {
        let res = TailscaleClient::get_peers().await;
        assert!(res.is_ok());
    }

    #[tokio::test]
    async fn test_p2p_transfer() {
        let (tx, mut rx) = mpsc::channel(1);
        
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let server = P2PServer::new(port);
        server.start(move |msg| {
            let _ = tx.try_send(msg);
        }).await.unwrap();

        let test_msg = Message {
            sender: "Tester".to_string(),
            content: MessageContent::Text("Ping".to_string()),
            timestamp: 12345,
        };

        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        P2PClient::send_message("127.0.0.1", port, test_msg.clone()).await.unwrap();

        let received = rx.recv().await.unwrap();
        if let MessageContent::Text(content) = received.content {
            assert_eq!(content, "Ping");
        } else {
            panic!("Wrong message type");
        }
    }
}

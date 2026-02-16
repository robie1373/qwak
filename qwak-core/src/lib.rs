use serde::{Deserialize, Serialize};
use anyhow::Result;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use std::process::Command;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Peer {
    pub name: String,
    pub ip: String,
    pub online: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub sender: String,
    pub content: String,
    pub timestamp: u64,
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
                    let mut buffer = [0; 4096]; // Increased buffer size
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

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn test_get_peers_real() {
        // This test requires Tailscale to be installed and running.
        // We just check if it returns a Result (it might be empty if no peers).
        let res = TailscaleClient::get_peers().await;
        assert!(res.is_ok(), "Tailscale discovery failed: {:?}", res.err());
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
            content: "Ping".to_string(),
            timestamp: 12345,
        };

        // Small delay to ensure server is listening
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        P2PClient::send_message("127.0.0.1", port, test_msg.clone()).await.unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(received.content, "Ping");
    }
}

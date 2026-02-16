use serde::{Deserialize, Serialize};
use anyhow::Result;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;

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

pub fn get_core_message() -> String {
    "Hello from Qwak Core!".to_string()
}

pub struct TailscaleClient;

impl TailscaleClient {
    pub async fn get_peers() -> Result<Vec<Peer>> {
        Ok(vec![
            Peer {
                name: "Alpha-Node".to_string(),
                ip: "127.0.0.1".to_string(), // Using localhost for testing
                online: true,
            },
        ])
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
                    let mut buffer = [0; 1024];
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
    async fn test_p2p_transfer() {
        let (tx, mut rx) = mpsc::channel(1);
        
        let server = P2PServer::new(0); // Random port
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener); // Free it up for the server (though there's a race here in tests, it's illustrative)

        let server = P2PServer::new(port);
        server.start(move |msg| {
            tx.try_send(msg).unwrap();
        }).await.unwrap();

        let test_msg = Message {
            sender: "Tester".to_string(),
            content: "Ping".to_string(),
            timestamp: 12345,
        };

        P2PClient::send_message("127.0.0.1", port, test_msg.clone()).await.unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(received.content, "Ping");
    }
}

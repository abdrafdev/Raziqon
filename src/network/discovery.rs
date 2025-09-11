use crate::network::message::Message;
use anyhow::Result;
use tokio::net::TcpStream;
use tokio_util::codec::LengthDelimitedCodec;
use tokio_util::codec::{FramedWrite, FramedRead};
use bytes::BytesMut;
use futures::{StreamExt, SinkExt};

#[allow(dead_code)]

pub struct Discovery {
    pub bootstrap_peers: Vec<String>, // "ip:port"
}

impl Discovery {
    pub fn new(bootstrap_peers: Vec<String>) -> Self {
        Self { bootstrap_peers }
    }

    /// Attempt to contact bootstrap peers and request their peerlist
    pub async fn bootstrap(&self) -> Result<Vec<String>> {
        let mut discovered_peers = Vec::new();
        for addr in &self.bootstrap_peers {
            if let Ok(peers) = self.request_peerlist(addr).await {
                discovered_peers.extend(peers);
            } else {
                eprintln!("[discovery] failed to contact {}: {:?}", addr, "connection failed");
            }
        }
        Ok(discovered_peers)
    }

    async fn request_peerlist(&self, addr: &str) -> Result<Vec<String>> {
        let stream = TcpStream::connect(addr).await?;
        let (r, w) = stream.into_split();
        let mut writer = FramedWrite::new(w, LengthDelimitedCodec::new());
        let mut reader = FramedRead::new(r, LengthDelimitedCodec::new());

        // Send Ping to start handshake
        let ping = Message::Ping { node_id: "bootstrap_client".to_string() };
        let payload = ping.to_bytes()?;
        writer.send(BytesMut::from(&payload[..]).into()).await?;
        // wait short time for response(s)
        if let Some(Ok(frame)) = reader.next().await {
            if let Ok(msg) = Message::from_bytes(&frame.freeze()) {
                match msg {
                    Message::PeerList { peers } => {
                        println!("[discovery] {} returned peerlist: {:?}", addr, peers);
                        return Ok(peers);
                    }
                    _ => {
                        // ignore
                    }
                }
            }
        }

        Ok(vec![])
    }

    /// Simple periodic gossip to send our known peers to another peer
    pub async fn gossip_peerlist(&self, target: &str, peers: Vec<String>) -> Result<()> {
        let stream = TcpStream::connect(target).await?;
        let (_r, w) = stream.into_split();
        let mut writer = FramedWrite::new(w, LengthDelimitedCodec::new());
        let msg = Message::PeerList { peers };
        let payload = msg.to_bytes()?;
        writer.send(BytesMut::from(&payload[..]).into()).await?;
        Ok(())
    }
}

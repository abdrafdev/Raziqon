use crate::network::message::Message;
use anyhow::Result;
use bytes::BytesMut;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};
use tokio::sync::mpsc;
use std::sync::Arc;
use futures::{StreamExt, SinkExt};

/// Type for notifying the rest of the node about inbound messages
pub type IncomingSender = mpsc::UnboundedSender<(SocketAddr, Message)>;

pub struct Server {
    bind_addr: String,
    incoming_tx: IncomingSender,
}

impl Server {
    pub fn new(bind_addr: String, incoming_tx: IncomingSender) -> Self {
        Self { bind_addr, incoming_tx }
    }

    pub async fn run(self: Arc<Self>) -> Result<()> {
        let listener = TcpListener::bind(&self.bind_addr).await?;
        println!("[network] Listening on {}", self.bind_addr);

        loop {
            let (socket, addr) = listener.accept().await?;
            let tx = self.incoming_tx.clone();
            tokio::spawn(Self::handle_connection(socket, addr, tx));
        }
    }

    async fn handle_connection(mut socket: TcpStream, addr: SocketAddr, incoming_tx: IncomingSender) {
        // Use length-delimited frames to separate messages.
        let (r, w) = socket.split();
        let mut reader = FramedRead::new(r, LengthDelimitedCodec::new());

        // Spawn writer to allow us to send replies if needed (simple example)
        let mut writer = FramedWrite::new(w, LengthDelimitedCodec::new());

        while let Some(Ok(frame)) = reader.next().await {
            let bytes = frame.freeze();
            match Message::from_bytes(&bytes) {
                Ok(msg) => {
                    // send to node logic
                    let _ = incoming_tx.send((addr, msg.clone()));
                    // For Ping -> respond Pong
                    match msg {
                        Message::Ping { node_id } => {
                            let reply = Message::Pong { node_id: node_id.clone() };
                            if let Ok(payload) = reply.to_bytes() {
                                let _ = writer.send(BytesMut::from(&payload[..]).into()).await;
                            }
                        }
                        _ => {}
                    }
                }
                Err(e) => {
                    eprintln!("[network] Failed to decode message from {}: {:?}", addr, e);
                }
            }
        }

        println!("[network] Connection closed: {}", addr);
    }
}

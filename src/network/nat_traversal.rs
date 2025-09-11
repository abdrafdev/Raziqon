use anyhow::{Result, anyhow};
use std::net::{SocketAddr, UdpSocket, IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};
use serde::{Serialize, Deserialize};

#[allow(dead_code)]

/// NAT traversal types
#[derive(Debug, Clone, PartialEq)]
pub enum NATType {
    None,           // No NAT (public IP)
    FullCone,       // Full cone NAT
    RestrictedCone, // Restricted cone NAT
    PortRestricted, // Port restricted cone NAT
    Symmetric,      // Symmetric NAT
    Unknown,        // Unable to determine
}

/// STUN server configuration
#[derive(Debug, Clone)]
pub struct STUNServer {
    pub address: String,
    pub port: u16,
    pub timeout: Duration,
}

/// NAT traversal manager
pub struct NATTraversal {
    pub nat_type: NATType,
    pub public_ip: Option<IpAddr>,
    pub public_port: Option<u16>,
    pub stun_servers: Vec<STUNServer>,
    pub last_detection: Option<Instant>,
}

/// STUN message types
#[derive(Serialize, Deserialize, Debug)]
pub enum STUNMessage {
    BindingRequest { transaction_id: [u8; 12] },
    BindingResponse { 
        transaction_id: [u8; 12],
        mapped_address: SocketAddr,
        source_address: SocketAddr,
    },
    ErrorResponse {
        transaction_id: [u8; 12],
        error_code: u16,
        error_message: String,
    },
}

impl NATTraversal {
    pub fn new() -> Self {
        Self {
            nat_type: NATType::Unknown,
            public_ip: None,
            public_port: None,
            stun_servers: vec![
                STUNServer {
                    address: "stun.l.google.com".to_string(),
                    port: 19302,
                    timeout: Duration::from_secs(5),
                },
                STUNServer {
                    address: "stun1.l.google.com".to_string(),
                    port: 19302,
                    timeout: Duration::from_secs(5),
                },
            ],
            last_detection: None,
        }
    }

    /// Detect NAT type and get public IP
    pub async fn detect_nat_type(&mut self) -> Result<NATType> {
        println!("[NAT] Detecting NAT type...");
        
        // Test 1: Direct connectivity test
        if self.test_direct_connectivity().await? {
            self.nat_type = NATType::None;
            println!("[NAT] No NAT detected - direct connectivity");
            return Ok(self.nat_type.clone());
        }

        // Test 2: STUN binding test
        let stun_result = self.perform_stun_test().await?;
        if let Some((public_ip, public_port)) = stun_result {
            self.public_ip = Some(public_ip);
            self.public_port = Some(public_port);
            
            // Test 3: NAT type classification
            self.nat_type = self.classify_nat_type().await?;
            println!("[NAT] Detected NAT type: {:?}", self.nat_type);
            println!("[NAT] Public address: {}:{}", public_ip, public_port);
        } else {
            self.nat_type = NATType::Unknown;
            println!("[NAT] Unable to determine NAT type");
        }

        self.last_detection = Some(Instant::now());
        Ok(self.nat_type.clone())
    }

    /// Test if we have direct connectivity (no NAT)
    async fn test_direct_connectivity(&self) -> Result<bool> {
        // Try to bind to a port and see if we can receive external connections
        let test_socket = UdpSocket::bind("0.0.0.0:0")?;
        let local_addr = test_socket.local_addr()?;
        
        // In a real implementation, you would have another node try to connect
        // For now, we'll assume direct connectivity if we can bind to 0.0.0.0
        Ok(local_addr.ip().is_unspecified())
    }

    /// Perform STUN binding test
    async fn perform_stun_test(&self) -> Result<Option<(IpAddr, u16)>> {
        for stun_server in &self.stun_servers {
            if let Ok(result) = self.query_stun_server(stun_server).await {
                return Ok(Some(result));
            }
        }
        Ok(None)
    }

    /// Query a specific STUN server
    async fn query_stun_server(&self, server: &STUNServer) -> Result<(IpAddr, u16)> {
        let server_addr = format!("{}:{}", server.address, server.port);
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_read_timeout(Some(server.timeout))?;

        // Generate transaction ID
        let transaction_id = self.generate_transaction_id();
        let request = STUNMessage::BindingRequest { transaction_id };

        // Send STUN request
        let request_data = bincode::serialize(&request)?;
        socket.send_to(&request_data, &server_addr)?;

        // Receive response
        let mut buffer = [0u8; 1024];
        let (bytes_received, _peer_addr) = socket.recv_from(&mut buffer)?;
        
        let response: STUNMessage = bincode::deserialize(&buffer[..bytes_received])?;
        
        match response {
            STUNMessage::BindingResponse { 
                mapped_address, 
                source_address: _,
                transaction_id: response_id 
            } => {
                if response_id == transaction_id {
                    Ok((mapped_address.ip(), mapped_address.port()))
                } else {
                    Err(anyhow!("Transaction ID mismatch"))
                }
            }
            STUNMessage::ErrorResponse { error_code, error_message, .. } => {
                Err(anyhow!("STUN error {}: {}", error_code, error_message))
            }
            _ => Err(anyhow!("Unexpected STUN response"))
        }
    }

    /// Classify NAT type based on STUN results
    async fn classify_nat_type(&self) -> Result<NATType> {
        // This is a simplified classification
        // In a real implementation, you would perform multiple tests
        
        if self.public_ip.is_some() {
            // If we got a response, it's likely a cone NAT
            // We can't easily distinguish between cone types without more tests
            Ok(NATType::FullCone)
        } else {
            Ok(NATType::Symmetric)
        }
    }

    /// Generate a random transaction ID for STUN
    fn generate_transaction_id(&self) -> [u8; 12] {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let mut id = [0u8; 12];
        rng.fill(&mut id);
        id
    }

    /// Get public address if available
    pub fn get_public_address(&self) -> Option<SocketAddr> {
        if let (Some(ip), Some(port)) = (self.public_ip, self.public_port) {
            Some(SocketAddr::new(ip, port))
        } else {
            None
        }
    }

    /// Check if NAT traversal is needed
    pub fn needs_nat_traversal(&self) -> bool {
        self.nat_type != NATType::None
    }

    /// Get NAT traversal recommendations
    pub fn get_traversal_recommendations(&self) -> Vec<String> {
        match self.nat_type {
            NATType::None => vec!["No NAT traversal needed".to_string()],
            NATType::FullCone => vec![
                "Full cone NAT detected".to_string(),
                "Port forwarding recommended for better connectivity".to_string(),
                "UPnP may be available for automatic port mapping".to_string(),
            ],
            NATType::RestrictedCone => vec![
                "Restricted cone NAT detected".to_string(),
                "Port forwarding recommended".to_string(),
                "Consider using a relay server for difficult connections".to_string(),
            ],
            NATType::PortRestricted => vec![
                "Port restricted NAT detected".to_string(),
                "Port forwarding required".to_string(),
                "Relay server recommended for peer connections".to_string(),
            ],
            NATType::Symmetric => vec![
                "Symmetric NAT detected".to_string(),
                "Most restrictive NAT type".to_string(),
                "Relay server or TURN server required".to_string(),
                "Consider using a VPN or different network".to_string(),
            ],
            NATType::Unknown => vec![
                "Unable to determine NAT type".to_string(),
                "Manual port forwarding recommended".to_string(),
                "Consider using a relay server".to_string(),
            ],
        }
    }

    /// Check if detection is recent (within last hour)
    pub fn is_detection_recent(&self) -> bool {
        if let Some(last) = self.last_detection {
            last.elapsed() < Duration::from_secs(3600)
        } else {
            false
        }
    }

    /// Force re-detection
    pub async fn force_redetection(&mut self) -> Result<NATType> {
        self.nat_type = NATType::Unknown;
        self.public_ip = None;
        self.public_port = None;
        self.detect_nat_type().await
    }
}

impl Default for NATTraversal {
    fn default() -> Self {
        Self::new()
    }
}

/// UPnP port mapping support
pub struct UPnPManager {
    pub enabled: bool,
    pub gateway_ip: Option<IpAddr>,
    pub mapped_ports: Vec<u16>,
}

impl UPnPManager {
    pub fn new() -> Self {
        Self {
            enabled: false,
            gateway_ip: None,
            mapped_ports: Vec::new(),
        }
    }

    /// Try to enable UPnP port mapping
    pub async fn enable_upnp(&mut self) -> Result<bool> {
        // In a real implementation, you would use a UPnP library
        // For now, we'll simulate the process
        println!("[UPnP] Attempting to enable UPnP...");
        
        // Simulate UPnP discovery
        if self.discover_gateway().await? {
            self.enabled = true;
            println!("[UPnP] UPnP enabled successfully");
            Ok(true)
        } else {
            println!("[UPnP] UPnP not available");
            Ok(false)
        }
    }

    /// Discover UPnP gateway
    async fn discover_gateway(&mut self) -> Result<bool> {
        // Simulate gateway discovery
        // In reality, you would send SSDP discovery messages
        self.gateway_ip = Some(Ipv4Addr::new(192, 168, 1, 1).into());
        Ok(true)
    }

    /// Map a port using UPnP
    pub async fn map_port(&mut self, internal_port: u16, external_port: u16) -> Result<bool> {
        if !self.enabled {
            return Err(anyhow!("UPnP not enabled"));
        }

        // Simulate port mapping
        println!("[UPnP] Mapping port {} -> {}", internal_port, external_port);
        self.mapped_ports.push(external_port);
        Ok(true)
    }

    /// Unmap a port
    pub async fn unmap_port(&mut self, external_port: u16) -> Result<bool> {
        if !self.enabled {
            return Err(anyhow!("UPnP not enabled"));
        }

        if let Some(pos) = self.mapped_ports.iter().position(|&p| p == external_port) {
            self.mapped_ports.remove(pos);
            println!("[UPnP] Unmapped port {}", external_port);
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

impl Default for UPnPManager {
    fn default() -> Self {
        Self::new()
    }
}

use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;

use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use tokio::net::UdpSocket;

use crate::models::DiscoveredTv;

#[derive(Deserialize)]
struct SamsungRestInfo {
    name: Option<String>,
    device: Option<SamsungDeviceInfo>,
}

#[derive(Deserialize)]
struct SamsungDeviceInfo {
    name: Option<String>,
    #[serde(rename = "modelName")]
    model_name: Option<String>,
    #[serde(rename = "wifiMac")]
    wifi_mac: Option<String>,
}

/// Discover Samsung TVs on the LAN via SSDP multicast (239.255.255.250:1900)
/// and enrich results using each TV's REST endpoint `http://<ip>:8001/api/v2/`.
pub async fn discover_samsung_tvs() -> Result<Vec<DiscoveredTv>> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.set_broadcast(true)?;
    let target: SocketAddr = "239.255.255.250:1900".parse()?;

    let probes = [
        "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: urn:samsung.com:device:RemoteControlReceiver:1\r\n\r\n",
        "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: urn:dial-multiscreen-org:service:dial:1\r\n\r\n",
    ];
    for p in probes {
        let _ = socket.send_to(p.as_bytes(), target).await;
    }

    let mut ips: HashSet<String> = HashSet::new();
    let deadline = tokio::time::Instant::now() + Duration::from_millis(2200);
    let mut buf = [0u8; 4096];

    while tokio::time::Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(remaining, socket.recv_from(&mut buf)).await {
            Ok(Ok((len, addr))) => {
                let text = String::from_utf8_lossy(&buf[..len]);
                let lower = text.to_ascii_lowercase();
                if lower.contains("samsung") || lower.contains("8001") || lower.contains("7676") {
                    ips.insert(addr.ip().to_string());
                }
            }
            _ => break,
        }
    }

    let client = Client::builder().timeout(Duration::from_secs(2)).build()?;
    let mut results = Vec::new();
    for ip in ips {
        let url = format!("http://{ip}:8001/api/v2/");
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(info) = resp.json::<SamsungRestInfo>().await {
                    let name = info
                        .device
                        .as_ref()
                        .and_then(|d| d.name.clone())
                        .or(info.name)
                        .unwrap_or_else(|| format!("Samsung TV ({ip})"));
                    let model = info.device.as_ref().and_then(|d| d.model_name.clone());
                    let mac = info.device.as_ref().and_then(|d| d.wifi_mac.clone());
                    results.push(DiscoveredTv { ip, name, model, mac });
                }
            }
        }
    }

    results.sort_by(|a, b| a.ip.cmp(&b.ip));
    Ok(results)
}

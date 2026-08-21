use anyhow::{Context, Result};
use regex::Regex;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub cpu_temp: u32,
    pub rsx_temp: u32,
    pub fan_speed: String,
    pub hdd_free: String,
    pub mem_usage: Option<String>,
    pub firmware: String,
    pub ip_address: String,
    pub mac_address: String,
    pub network_type: String,
    pub uptime_session: Option<String>,
    pub uptime_lifetime: Option<String>,
    pub power_cycles: Option<String>,
    pub mounted_disc: Option<String>,
}

#[derive(Clone)]
pub struct Ps3Client {
    host: String,
    port: u16,
    client: reqwest::Client,
}

impl Ps3Client {
    pub fn new(host: &str, port: u16, timeout_secs: u64) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .unwrap_or_default();
        Self {
            host: host.to_string(),
            port,
            client,
        }
    }

    fn url(&self, path: &str) -> String {
        let clean_path = path.trim_start_matches('/');
        format!("http://{}:{}/{}", self.host, self.port, clean_path)
    }

    pub async fn get_status(&self) -> Result<SystemStatus> {
        let url = self.url("cpursx.ps3");
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to reach PS3 webMAN at {}", url))?;
        let html = resp.text().await?;

        let cpu_re = Regex::new(r"CPU:\s*([0-9]+)\s*Â?°C")?;
        let rsx_re = Regex::new(r"RSX:\s*([0-9]+)\s*Â?°C")?;
        let fan_re = Regex::new(r"FAN SPEED:\s*([0-9]+%)(?:\s*\(([0-9a-fxA-FX]+)\))?")?;
        let hdd_re = Regex::new(r"HDD:\s*([0-9\.]+\s*GB free)")?;
        let mem_re = Regex::new(r"MEM:\s*([0-9,]+\s*KB\s*\([^\)]+\))")?;
        let fw_re = Regex::new(r"Firmware:\s*([0-9\.]+\s*CEX\s*Cobra\s*[0-9\.]+)")?;
        let net_re = Regex::new(r"MAC Addr\s*:\s*([A-F0-9:]+)\s*-\s*([0-9\.]+)\s*(\w+)")?;
        let life_re = Regex::new(r"([0-9]+d\s+[0-9:]+)\s*â?•\s*([0-9,]+\s*ON)")?;
        let sess_re = Regex::new(r"(\d{2}:\d{2}:\d{2})\s*(?:<br>|\n|\r)\s*\d+d")?;
        let mount_re = Regex::new(r"/dev_bdvd\s*->\s*(/dev_[^\r\n<]+)")?;

        let cpu_temp = cpu_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(0);

        let rsx_temp = rsx_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(0);

        let fan_speed = fan_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| "Auto".to_string());

        let hdd_free = hdd_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        let mem_usage = mem_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string());

        let firmware = fw_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| "4.93 CEX Cobra 8.5".to_string());

        let net_cap = net_re.captures(&html);
        let mac_address = net_cap
            .as_ref()
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        let ip_address = net_cap
            .as_ref()
            .and_then(|c| c.get(2))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| self.host.clone());
        let network_type = net_cap
            .as_ref()
            .and_then(|c| c.get(3))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| "WLAN".to_string());

        let uptime_session = sess_re
            .captures(&html)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string());

        let life_cap = life_re.captures(&html);
        let uptime_lifetime = life_cap
            .as_ref()
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string());
        let power_cycles = life_cap
            .as_ref()
            .and_then(|c| c.get(2))
            .map(|m| m.as_str().to_string());

        let mounted_disc = mount_re.captures(&html).and_then(|c| c.get(1)).map(|m| {
            m.as_str()
                .replace(" / ", "/")
                .replace("//", "/")
                .trim()
                .to_string()
        });

        Ok(SystemStatus {
            cpu_temp,
            rsx_temp,
            fan_speed,
            hdd_free,
            mem_usage,
            firmware,
            ip_address,
            mac_address,
            network_type,
            uptime_session,
            uptime_lifetime,
            power_cycles,
            mounted_disc,
        })
    }

    pub async fn popup(&self, message: &str) -> Result<()> {
        let encoded = urlencoding_simple(message);
        let url = format!("{}?{}", self.url("popup.ps3"), encoded);
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn mount(&self, path: &str) -> Result<()> {
        let clean = path.trim_start_matches('/');
        let url = format!("{}/{}", self.url("mount.ps3"), clean);
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn unmount(&self) -> Result<()> {
        let url = self.url("mount.ps3/unmount");
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn refresh(&self) -> Result<()> {
        let url = self.url("refresh.ps3?xmb");
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn restart(&self) -> Result<()> {
        let url = self.url("restart.ps3");
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<()> {
        let url = self.url("shutdown.ps3");
        self.client.get(&url).send().await?;
        Ok(())
    }

    pub async fn rip_disc(&self) -> Result<()> {
        let url = self.url("copy.ps3/dev_bdvd");
        self.client.get(&url).send().await?;
        Ok(())
    }
}

fn urlencoding_simple(s: &str) -> String {
    let mut result = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(b as char);
            }
            b' ' => result.push('+'),
            _ => {
                result.push_str(&format!("%{:02X}", b));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_encoding() {
        assert_eq!(urlencoding_simple("Hello World!"), "Hello+World%21");
    }
}

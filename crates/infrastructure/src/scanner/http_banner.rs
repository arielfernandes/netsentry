use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const IO_TIMEOUT: Duration = Duration::from_millis(700);

pub fn service_banner(ip: IpAddr, port: u16, service: &str) -> Option<String> {
    match service {
        "http" | "dev-http" => http_banner(ip, port),
        "ssh" | "ftp" | "smtp" | "smtp-tls" => greeting_banner(ip, port),
        _ => None,
    }
}

fn greeting_banner(ip: IpAddr, port: u16) -> Option<String> {
    let addr = SocketAddr::new(ip, port);
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).ok()?;
    stream.set_read_timeout(Some(IO_TIMEOUT)).ok()?;
    let mut buffer = [0u8; 512];
    let read = stream.read(&mut buffer).ok()?;
    if read == 0 {
        return None;
    }
    let text = String::from_utf8_lossy(&buffer[..read]);
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        None
    } else {
        Some(truncate(line))
    }
}

pub fn http_banner(ip: IpAddr, port: u16) -> Option<String> {
    let addr = SocketAddr::new(ip, port);
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).ok()?;
    stream.set_read_timeout(Some(IO_TIMEOUT)).ok()?;
    stream.set_write_timeout(Some(CONNECT_TIMEOUT)).ok()?;
    let request = format!(
        "GET / HTTP/1.1\r\nHost: {ip}\r\nConnection: close\r\nUser-Agent: netsentry\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).ok()?;

    let mut raw = Vec::new();
    stream.take(8192).read_to_end(&mut raw).ok()?;
    let text = String::from_utf8_lossy(&raw);

    header(&text, "server").or_else(|| title(&text))
}

fn header(text: &str, name: &str) -> Option<String> {
    for line in text.lines() {
        if line.is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':')
            && key.trim().eq_ignore_ascii_case(name)
        {
            let value = value.trim();
            if !value.is_empty() {
                return Some(truncate(value));
            }
        }
    }
    None
}

fn title(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let start = lower.find("<title>")? + "<title>".len();
    let end = lower[start..].find("</title>")? + start;
    let value = text[start..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(truncate(value))
    }
}

fn truncate(value: &str) -> String {
    let clean: String = value.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > 48 {
        clean.chars().take(47).chain(['…']).collect()
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_server_header() {
        let response = "HTTP/1.1 200 OK\r\nServer: nginx/1.24\r\n\r\n<title>Home</title>";
        assert_eq!(header(response, "server"), Some("nginx/1.24".to_string()));
    }

    #[test]
    fn falls_back_to_title() {
        let response =
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><title>Hikvision</title>";
        assert_eq!(header(response, "server"), None);
        assert_eq!(title(response), Some("Hikvision".to_string()));
    }
}

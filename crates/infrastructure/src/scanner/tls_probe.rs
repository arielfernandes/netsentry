use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use native_tls::TlsConnector;
use x509_parser::prelude::*;

const TLS_PORTS: &[u16] = &[443, 465, 563, 636, 853, 989, 990, 993, 995, 8443, 9443];

pub fn is_tls_port(port: u16) -> bool {
    TLS_PORTS.contains(&port)
}

pub fn probe_cert(ip: IpAddr, port: u16, timeout: Duration) -> Option<String> {
    let connector = TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .ok()?;

    let addr = SocketAddr::new(ip, port);
    let tcp = TcpStream::connect_timeout(&addr, timeout).ok()?;
    tcp.set_read_timeout(Some(timeout)).ok()?;
    tcp.set_write_timeout(Some(timeout)).ok()?;

    let stream = connector.connect(&ip.to_string(), tcp).ok()?;
    let der = stream.peer_certificate().ok()??.to_der().ok()?;
    shutdown(stream);

    let (_, cert) = X509Certificate::from_der(&der).ok()?;
    Some(summarize(&cert))
}

fn shutdown<S: Read + Write>(mut stream: native_tls::TlsStream<S>) {
    let _ = stream.shutdown();
}

fn summarize(cert: &X509Certificate) -> String {
    let subject = common_name(cert.subject()).unwrap_or_else(|| cert.subject().to_string());
    let issuer = common_name(cert.issuer()).unwrap_or_else(|| cert.issuer().to_string());
    let expires = cert.validity().not_after.to_string();
    let valid = cert.validity().is_valid();
    let flag = if valid { "" } else { " EXPIRED" };
    format!("TLS {subject} · {issuer} · exp {expires}{flag}")
}

fn common_name(name: &X509Name) -> Option<String> {
    name.iter_common_name()
        .next()
        .and_then(|cn| cn.as_str().ok())
        .map(|s| s.to_string())
}

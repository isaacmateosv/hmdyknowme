//! Baja el paquete de cartas del repositorio.

use cmc_core::{packs, ExtraCard};
use std::time::Duration;

const URL: &str = "https://raw.githubusercontent.com/isaacmateosv/hmdyknowme/main/packs/cards.json";

pub fn pack() -> Result<Vec<ExtraCard>, String> {
    fetch(URL, true)
}

fn fetch(url: &str, https_only: bool) -> Result<Vec<ExtraCard>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(https_only)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(|e| e.to_string())?;
    if response.status() != 200 {
        return Err(format!("respuesta {}", response.status()));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(packs::MAX_BYTES as u64);
    let json = body.read_to_vec().map_err(|e| e.to_string())?;
    packs::parse(&json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    /// Servidor local de una sola respuesta.
    fn serve(status: &'static str, body: Vec<u8>) -> String {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", server.local_addr().unwrap());
        thread::spawn(move || {
            let (mut client, _) = server.accept().unwrap();
            let _ = client.read(&mut [0; 2048]);
            let head = format!("HTTP/1.1 {status}\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = client.write_all(head.as_bytes());
            let _ = client.write_all(&body);
        });
        url
    }

    #[test]
    fn downloads_and_checks() {
        let pack = include_bytes!("../../packs/cards.json").to_vec();
        assert!(!fetch(&serve("200 OK", pack.clone()), false)
            .unwrap()
            .is_empty());
        assert!(
            fetch(&serve("200 OK", pack.clone()), true).is_err(),
            "solo https"
        );
        assert!(fetch(&serve("404 Not Found", pack.clone()), false).is_err());
        assert!(
            fetch(&serve("302 Found", pack), false).is_err(),
            "no sigue redirecciones"
        );
        assert!(fetch(&serve("200 OK", vec![b' '; packs::MAX_BYTES + 10]), false).is_err());
    }
}

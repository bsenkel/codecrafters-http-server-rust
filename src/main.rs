use anyhow::Result;
use log::{debug, error};
use std::{io::Read, io::Write};
use std::{net::TcpListener, net::TcpStream};

fn main() -> Result<()> {
    env_logger::init();

    let listener = TcpListener::bind("127.0.0.1:4221")?;
    debug!("Server listens on http://127.0.0.1:4221");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream) {
                    error!("Connection error: {error:#}");
                }
            }
            Err(error) => {
                error!("Error accepting the connection: {error}");
            }
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> Result<()> {
    if let Ok(address) = stream.peer_addr() {
        debug!("Accepted connection from {address}");
    }

    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer)?;

    let request = String::from_utf8_lossy(&buffer[..bytes_read]);
    debug!("request: {request:?}");

    let request_line = request.lines().next().unwrap_or("");
    let mut parts = request_line.split_whitespace();

    let method = parts.next();
    let path = parts.next();

    debug!("method: {method:?}, path: {path:?}");

    let response = match (method, path) {
        (Some("GET"), Some("/")) => "HTTP/1.1 200 OK\r\n\r\n",
        _ => "HTTP/1.1 404 Not Found\r\n\r\n",
    };

    stream.write_all(response.as_bytes())?;

    Ok(())
}

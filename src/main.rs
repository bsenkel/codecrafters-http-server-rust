use anyhow::Result;
use log::{debug, error, info};
use std::{io::Read, io::Write};
use std::{net::TcpListener, net::TcpStream};

fn main() -> Result<()> {
    env_logger::init();

    let listener = TcpListener::bind("127.0.0.1:4221")?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream) {
                    error!("Connection error: {error}");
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
    info!("Accepted new connection");

    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer)?;

    let message = String::from_utf8_lossy(&buffer[..bytes_read]);
    debug!("Result: {message}");

    let response = if message.starts_with("GET / ") {
        "HTTP/1.1 200 OK\r\n\r\n"
    } else {
        "HTTP/1.1 404 Not Found\r\n\r\n"
    };

    stream.write_all(response.as_bytes())?;

    Ok(())
}

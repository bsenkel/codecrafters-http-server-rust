use anyhow::Result;
use std::{io::Read, io::Write};
use std::{net::TcpListener, net::TcpStream};

fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:4221")?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream) {
                    eprintln!("Connection error: {error}");
                }
            }
            Err(error) => {
                eprintln!("Error accepting the connection: {error}");
            }
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> Result<()> {
    println!("Accepted new connection");

    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer)?;

    let message = String::from_utf8_lossy(&buffer[..bytes_read]);
    println!("Result: {}", message);
    let response: String = if message.contains("GET / ") {
        "HTTP/1.1 200 OK\r\n\r\n".to_string()
    } else {
        "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
    };

    stream.write_all(response.as_bytes())?;

    Ok(())
}

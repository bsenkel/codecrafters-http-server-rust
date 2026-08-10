#[allow(unused_imports)]
use std::net::TcpListener;
use std::{io::Read, io::Write};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");

                let mut buffer = [0; 30];
                _stream.read_exact(&mut buffer).unwrap();

                let message = String::from_utf8_lossy(&buffer);
                println!("Result: {}", message);
                let response: String = if message.contains(" / ") {
                    "HTTP/1.1 200 OK\r\n\r\n".to_string()
                } else {
                    "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
                };

                _stream.write_all(response.as_bytes()).unwrap();
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

use std::io::{Read, Write};
use std::net::TcpStream;

fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:80").expect("Failed to connect");

    // 1. Read the greeting so the receive buffer is empty
    let mut buffer = [0u8; 4096];
    if let Ok(n) = stream.read(&mut buffer) {
        println!("Server says: {}", String::from_utf8_lossy(&buffer[..n]));
    }

    let _ = stream.write_all(b"pong");
}

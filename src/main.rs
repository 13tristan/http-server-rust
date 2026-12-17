use core::panic;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

fn handle_client(mut stream: TcpStream) {
    println!("Client connected! :{}", stream.peer_addr().unwrap());
    let mut buffer = [0u8; 4096];
    let msg = "Ping!".to_string();
    let _ = stream.write_all(&String::into_bytes(msg)); //send ping to client

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("Client disconnected! : {}", stream.peer_addr().unwrap());
                break;
            }
            Ok(n) => {
                println!("Client says: {}", String::from_utf8_lossy(&buffer[..n])) // read pong from client
            }
            Err(err) => eprintln!("{}", err),
        }
    }
}
fn main() {
    let listener = TcpListener::bind("127.0.0.1:80");

    let listener = match listener {
        Err(err) => {
            panic!("{}", err);
        }
        Ok(listener) => {
            println!("Server started on {:?}", listener.local_addr().unwrap());
            listener
        }
    };

    for stream in listener.incoming() {
        handle_client(stream.unwrap());
    }
}

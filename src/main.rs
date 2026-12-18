use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
};

use crate::{parse::parse, response::ResponseHeader};

mod parse;
mod response;

fn handle_client(mut stream: TcpStream) {
    println!("Client connected! :{}", stream.peer_addr().unwrap());
    let mut buffer = [0u8; 4096];
    match stream.read(&mut buffer) {
        Ok(0) => {
            println!("Client disconnected! : {}", stream.peer_addr().unwrap());
        }
        Ok(n) => {
            // read bytes from client
            parse(&buffer[..n]);
        }
        Err(err) => {
            eprint!("{err}");
        }
    }
    println!("EOF");

    let header = ResponseHeader {
        request_line: "HTTP/1.1 200 OK".to_string(),
        content_type: "text/plain".to_string(),
        body: String::from("Hello From Server!"),
    };
    // send bytes to client
    stream.write_all(header.format().as_bytes()).unwrap();
}
fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:80")?;

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_client(stream);
    }
    Ok(())
}

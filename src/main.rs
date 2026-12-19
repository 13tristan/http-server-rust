use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
};

use crate::{
    parse::parse,
    response::{ResponseHeader, content_types::ContentTypes, response_code::ResponseCode},
};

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

    // construct the response header
    let header = ResponseHeader::new()
        .response_code(ResponseCode::NotFound)
        .content_type(ContentTypes::TextHtml)
        .body(String::from("<h1>404 Not Found</h1>"))
        .format();

    // send bytes to client
    stream.write_all(header.as_bytes()).unwrap();
    println!("EOF");
}
fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:80")?;

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_client(stream);
    }
    Ok(())
}

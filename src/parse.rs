pub fn parse(buffer: &[u8]) {
    println!("Client says: {}", String::from_utf8_lossy(buffer));
    let req = String::from_utf8_lossy(buffer);
}
    
use std::net::TcpStream;
use std::io::{Read, Write};


fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:13567").unwrap();
    stream.write(b"Ping!").unwrap();
    let mut buffer = [0; 512];
    stream.read(&mut buffer).unwrap();
    println!("Received: {}", String::from_utf8_lossy(&buffer[..]));
}

use std::io::prelude::*;
use std::net::{TcpListener, TcpStream};



fn handle_client(stream: TcpStream) -> std::io::Result<()>{ 
    let mut msg = [0; 128];
    let mut _stream = stream;

    _stream.read(&mut msg)?;
    println!("Received: {}", String::from_utf8_lossy(&msg[..]));
    _stream.write_all(b"Pong!\n")?;
    Ok(())
}



fn main() -> std::io::Result<()>{
    let _listener = TcpListener::bind("127.0.0.1:13567")?;

    for stream in _listener.incoming() {
        match stream {
            Ok(stream) => {
                std::thread::spawn(|| handle_client(stream));
            }
            Err(e) => {
                println!("Error: {}\n", e);
            }
        }

    }
    Ok(())
}





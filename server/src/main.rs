use std::io::{Read, Write};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;

    println!("Server is running on port");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("New connection established");

                let mut buffer = [0; 1024];
                stream.read(&mut buffer)?;

                stream.write_all(b"{name:'Kunal'}")?;
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }

    Ok(())
}

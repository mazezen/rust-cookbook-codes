use std::io::{self, Read, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    stream.write_all(b"ping")?;

    let mut buf = [0u8; 4];
    stream.read_exact(&mut buf)?;
    println!("echo: {}", std::str::from_utf8(&buf).unwrap_or("<binary>"));

    assert_eq!(&buf, b"ping");
    Ok(())
}

//! Joins its standard input and output to a port on this computer.
//!
//! Started from inside WSL, once per connection, by the listener in
//! `strix_desktop_services::bridge`. It can only ever reach 127.0.0.1.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::process::ExitCode;
use std::thread;

fn copy(mut from: impl Read, mut to: impl Write) {
    let mut buffer = [0; 64 * 1024];
    while let Ok(count @ 1..) = from.read(&mut buffer) {
        // Flushing each piece keeps streamed answers immediate.
        if to
            .write_all(&buffer[..count])
            .and_then(|()| to.flush())
            .is_err()
        {
            break;
        }
    }
}

fn relay(port: u16) -> io::Result<()> {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    stream.set_nodelay(true)?;
    let mut upload = stream.try_clone()?;
    thread::spawn(move || {
        copy(io::stdin().lock(), &mut upload);
        let _ = upload.shutdown(Shutdown::Write);
    });
    copy(stream, io::stdout().lock());
    Ok(())
}

fn main() -> ExitCode {
    let port = std::env::args().nth(1).and_then(|text| text.parse().ok());
    match port.map(relay) {
        Some(Ok(())) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

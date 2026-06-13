use std::env;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

fn is_port_open(ip: &str, port: u16) -> bool {
    let addr = format!("{}:{}", ip, port);

    if let Ok(mut addrs) = addr.to_socket_addrs() {
        if let Some(socket_addr) = addrs.next() {
            return TcpStream::connect_timeout(
                &socket_addr,
                Duration::from_millis(150), 
            )
            .is_ok();
        }
    }

    false
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: tool <ip>");
        return;
    }

    let ip = &args[1];

    println!("Scanning IP: {}", ip);
    println!("Scanning ports 1-10000...\n");

    let mut open_count = 0;

    for port in 1..10000 {
        if is_port_open(ip, port) {
            println!("Port {} is OPEN", port);
            open_count += 1;
        }
    }

    println!("\nScan complete.");
    println!("Open ports found: {}", open_count);
}
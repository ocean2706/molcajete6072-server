use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use molcajete_protocol::Instruction;

fn handle_client(mut stream: TcpStream) {
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_else(|_| "unknown".into());
    let mut buf = String::new();
    let mut tmp = [0u8; 4096];

    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.push_str(&String::from_utf8_lossy(&tmp[..n]));
                while let Ok(Some((inst, consumed))) = Instruction::parse(&buf) {
                    buf.drain(..consumed);
                    if inst.opcode == "select" {
                        let proto = inst.args.first().map(String::as_str).unwrap_or("");
                        // Respond with `args` handshake (stubbed until protocol drivers are wired)
                        let reply = Instruction::new("args", vec!["VERSION_1_5_0".into(), proto.into()]);
                        let _ = stream.write_all(reply.encode().as_bytes());
                    } else if inst.opcode == "disconnect" {
                        return;
                    }
                }
            }
            Err(e) => {
                eprintln!("[{peer}] read error: {e}");
                break;
            }
        }
    }
}

fn main() {
    let addr = std::env::var("MOLCAJETE_BIND").unwrap_or_else(|_| "127.0.0.1:4822".to_string());
    let listener = TcpListener::bind(&addr).expect("failed to bind molcajete-daemon");
    println!("molcajete-daemon listening on {addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                thread::spawn(move || handle_client(s));
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
}

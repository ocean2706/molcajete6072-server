mod drivers;
mod session;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use molcajete_protocol::Instruction;
use session::SessionRegistry;

fn send_inst(stream: &mut TcpStream, inst: &Instruction) -> std::io::Result<()> {
    stream.write_all(inst.encode().as_bytes())
}

fn handle_client(mut stream: TcpStream, registry: SessionRegistry) {
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_else(|_| "unknown".into());
    let mut buf = String::new();
    let mut tmp = [0u8; 4096];
    let mut active_driver: Option<Box<dyn drivers::ProtocolDriver>> = None;
    let mut session_id: Option<String> = None;

    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.push_str(&String::from_utf8_lossy(&tmp[..n]));
                while let Ok(Some((inst, consumed))) = Instruction::parse(&buf) {
                    buf.drain(..consumed);
                    match inst.opcode.as_str() {
                        "select" => {
                            let proto = inst.args.first().map(String::as_str).unwrap_or("");
                            if let Some(drv) = drivers::get_driver(proto) {
                                let args: Vec<String> = drv.args().iter().map(|s| (*s).to_string()).collect();
                                let _ = send_inst(&mut stream, &Instruction::new("args", args));
                                active_driver = Some(drv);
                            } else {
                                let _ = send_inst(&mut stream, &Instruction::new("error", vec![format!("Unsupported protocol: {proto}"), "519".into()]));
                                return;
                            }
                        }
                        "connect" => {
                            if let Some(ref drv) = active_driver {
                                let info = registry.create(drv.name());
                                session_id = Some(info.id.clone());
                                let _ = send_inst(&mut stream, &Instruction::new("ready", vec![info.id]));
                            }
                        }
                        "disconnect" => {
                            if let Some(ref id) = session_id {
                                registry.remove(id);
                            }
                            return;
                        }
                        _ => {
                            if let Some(ref drv) = active_driver {
                                for reply in drv.handle_instruction(&inst) {
                                    let _ = send_inst(&mut stream, &reply);
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("[{peer}] read error: {e}");
                break;
            }
        }
    }

    if let Some(ref id) = session_id {
        registry.remove(id);
    }
}

fn main() {
    let addr = std::env::var("MOLCAJETE_BIND").unwrap_or_else(|_| "127.0.0.1:4822".to_string());
    let listener = TcpListener::bind(&addr).expect("failed to bind molcajete-daemon");
    let registry = SessionRegistry::default();
    println!("molcajete-daemon listening on {addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let reg = registry.clone();
                thread::spawn(move || handle_client(s, reg));
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
}

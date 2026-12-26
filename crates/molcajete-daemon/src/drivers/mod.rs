use molcajete_protocol::Instruction;

/// Trait implemented by each protocol driver (SSH, VNC, RDP, Telnet, Kubernetes).
pub trait ProtocolDriver: Send + Sync {
    fn name(&self) -> &'static str;
    /// Parameter names advertised in the `args` handshake instruction.
    fn args(&self) -> &'static [&'static str];
    /// Handle an incoming client instruction during an active session.
    fn handle_instruction(&self, inst: &Instruction) -> Vec<Instruction> {
        match inst.opcode.as_str() {
            "sync" => vec![inst.clone()],
            _ => Vec::new(),
        }
    }
}

pub struct SshDriver;
impl ProtocolDriver for SshDriver {
    fn name(&self) -> &'static str { "ssh" }
    fn args(&self) -> &'static [&'static str] {
        &["VERSION_1_5_0", "hostname", "port", "username", "password", "private-key", "passphrase", "font-name", "font-size"]
    }
}

pub struct VncDriver;
impl ProtocolDriver for VncDriver {
    fn name(&self) -> &'static str { "vnc" }
    fn args(&self) -> &'static [&'static str] {
        &["VERSION_1_5_0", "hostname", "port", "password", "color-depth", "cursor", "read-only"]
    }
}

pub struct RdpDriver;
impl ProtocolDriver for RdpDriver {
    fn name(&self) -> &'static str { "rdp" }
    fn args(&self) -> &'static [&'static str] {
        &["VERSION_1_5_0", "hostname", "port", "username", "password", "domain", "security", "ignore-cert", "width", "height"]
    }
}

pub struct TelnetDriver;
impl ProtocolDriver for TelnetDriver {
    fn name(&self) -> &'static str { "telnet" }
    fn args(&self) -> &'static [&'static str] {
        &["VERSION_1_5_0", "hostname", "port", "username", "password", "font-name", "font-size"]
    }
}

pub struct KubernetesDriver;
impl ProtocolDriver for KubernetesDriver {
    fn name(&self) -> &'static str { "kubernetes" }
    fn args(&self) -> &'static [&'static str] {
        &["VERSION_1_5_0", "hostname", "port", "namespace", "pod", "container", "exec-command", "ca-cert", "client-cert", "client-key"]
    }
}

pub fn get_driver(protocol: &str) -> Option<Box<dyn ProtocolDriver>> {
    match protocol {
        "ssh" => Some(Box::new(SshDriver)),
        "vnc" => Some(Box::new(VncDriver)),
        "rdp" => Some(Box::new(RdpDriver)),
        "telnet" => Some(Box::new(TelnetDriver)),
        "kubernetes" => Some(Box::new(KubernetesDriver)),
        _ => None,
    }
}

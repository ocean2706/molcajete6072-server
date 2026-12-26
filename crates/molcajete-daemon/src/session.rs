use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub id: String,
    pub protocol: String,
    pub created_at: u64,
}

#[derive(Default, Clone)]
pub struct SessionRegistry {
    inner: Arc<Mutex<HashMap<String, SessionInfo>>>,
    counter: Arc<Mutex<u64>>,
}

impl SessionRegistry {
    pub fn create(&self, protocol: &str) -> SessionInfo {
        let mut c = self.counter.lock().unwrap();
        *c += 1;
        let id = format!("molcajete-{}", *c);
        let created_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let info = SessionInfo { id: id.clone(), protocol: protocol.to_string(), created_at };
        self.inner.lock().unwrap().insert(id, info.clone());
        info
    }

    pub fn remove(&self, id: &str) {
        self.inner.lock().unwrap().remove(id);
    }

    pub fn count(&self) -> usize {
        self.inner.lock().unwrap().len()
    }
}

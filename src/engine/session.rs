use serde::Serialize;
use serde_json::Value;
#[derive(Debug, Serialize)]
pub struct Entry {
    pub benchmark: String,
    pub context: Value,
    pub result: Value,
}
#[derive(Debug, Default, Serialize)]
pub struct Session {
    pub entries: Vec<Entry>,
}
impl Session {
    pub fn record<T: Serialize>(&mut self, benchmark: &str, context: Value, result: &T) {
        self.entries.push(Entry {
            benchmark: benchmark.into(),
            context,
            result: serde_json::to_value(result).expect("Result serialization failed"),
        });
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}
impl Session {
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

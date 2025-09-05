use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json;

#[allow(dead_code)]
pub fn serialize<T: Serialize>(item: &T) -> String {
    serde_json::to_string(item).unwrap()
}

#[allow(dead_code)]
pub fn deserialize<T: DeserializeOwned>(data: &str) -> T {
    serde_json::from_str(data).unwrap()
}
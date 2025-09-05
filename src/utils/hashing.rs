use ring::digest::{Context, SHA256};

pub fn hash(data: &str) -> String {
    let mut context = Context::new(&SHA256);
    context.update(data.as_bytes());
    let digest = context.finish();
    hex::encode(digest.as_ref())
}
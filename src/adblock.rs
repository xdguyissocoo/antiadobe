pub struct AdBlocker;

impl AdBlocker {
    pub fn new() -> Self {
        AdBlocker
    }

    pub fn should_block(&self, _url: &str, _resource_type: &str, _doc_host: &str) -> Option<String> {
        None
    }
}
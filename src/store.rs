use std::collections::HashMap;

pub struct Store {
    entries: HashMap<String, i32>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl Store {
    pub fn load(&self, label: &str) -> Option<&i32> {
        self.entries.get(label)
    }
    pub fn store(&mut self, label: &str, value: i32) {
        self.entries.insert(label.into(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_load_succeeds() {
        let mut store = Store::new();

        store.store("LABEL", 10);

        assert_eq!(Some(&10), store.load("LABEL"));
    }
    #[test]
    fn store_and_load_fails() {
        let mut store = Store::new();

        store.store("LABEL", 10);

        assert_eq!(None, store.load("BAD"));
    }
}
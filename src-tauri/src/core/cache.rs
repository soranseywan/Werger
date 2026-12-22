use std::collections::{HashMap, VecDeque};

/// Lightweight bounded FIFO cache so repeated translations resolve in <1ms.
#[derive(Debug)]
pub struct TranslationCache {
    capacity: usize,
    map: HashMap<String, CachedEntry>,
    order: VecDeque<String>,
}

#[derive(Debug, Clone)]
pub struct CachedEntry {
    pub translated_text: String,
    pub detected_source_lang: String,
    pub provider_name: String,
}

impl TranslationCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            map: HashMap::with_capacity(capacity.min(256)),
            order: VecDeque::with_capacity(capacity.min(256)),
        }
    }

    pub fn make_key(
        provider: &str,
        source_lang: &str,
        target_lang: &str,
        tone: &str,
        text: &str,
    ) -> String {
        format!("{provider}|{source_lang}|{target_lang}|{tone}|{text}")
    }

    pub fn get(&self, key: &str) -> Option<CachedEntry> {
        self.map.get(key).cloned()
    }

    pub fn insert(&mut self, key: String, entry: CachedEntry) {
        if self.map.contains_key(&key) {
            self.map.insert(key, entry);
            return;
        }
        if self.order.len() >= self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, entry);
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_oldest_when_full() {
        let mut cache = TranslationCache::new(2);
        cache.insert(
            "a".into(),
            CachedEntry {
                translated_text: "1".into(),
                detected_source_lang: "en".into(),
                provider_name: "google_free".into(),
            },
        );
        cache.insert(
            "b".into(),
            CachedEntry {
                translated_text: "2".into(),
                detected_source_lang: "en".into(),
                provider_name: "google_free".into(),
            },
        );
        cache.insert(
            "c".into(),
            CachedEntry {
                translated_text: "3".into(),
                detected_source_lang: "en".into(),
                provider_name: "google_free".into(),
            },
        );
        assert!(cache.get("a").is_none());
        assert_eq!(cache.get("b").unwrap().translated_text, "2");
        assert_eq!(cache.get("c").unwrap().translated_text, "3");
    }
}

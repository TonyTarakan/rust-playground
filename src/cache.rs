//! Упражнение: реализуйте LRU cache самостоятельно.
//!
//! Рекомендация: сначала попробуйте написать версию на Box<Node> + сырых
//! указателях (как интрузивный список в C++) — увидите, где именно
//! borrow checker не даст скомпилироваться. Только после этого
//! переходите на arena/индексы (Vec<Node> + usize вместо указателей).
//!
//! Не подсматривайте в готовое решение, пока не упрётесь сами —
//! в этом весь смысл упражнения.

use std::collections::HashMap;
use std::hash::Hash;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>, // ключ -> индекс узла в nodes
    nodes: Vec<Node<K, V>>, // сами узлы, физически смежно
    free: Vec<usize>,       // индексы удалённых узлов, для переиспользования
    head: Option<usize>,    // индекс MRU-узла
    tail: Option<usize>,    // индекс LRU-узла
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
            free: Vec::new(),
            head: None,
            tail: None,
        }
    }

    /// Возвращает значение и помечает ключ как most-recently-used.
    pub fn get(&mut self, _key: &K) -> Option<&V> {
        todo!("найти узел, переместить в начало списка, вернуть ссылку на значение")
    }

    /// Вставляет или обновляет значение. При превышении capacity
    /// вытесняет least-recently-used элемент.
    pub fn put(&mut self, _key: K, _value: V) {
        todo!(
            "если ключ есть — обновить и переместить в начало; иначе вставить, при переполнении вытеснить LRU"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_get_put() {
        let mut cache = LruCache::new(2);
        cache.put(1, "a");
        cache.put(2, "b");
        assert_eq!(cache.get(&1), Some(&"a"));
    }

    // #[test]
    // fn evicts_least_recently_used() {
    //     let mut cache = LruCache::new(2);
    //     cache.put(1, "a");
    //     cache.put(2, "b");
    //     cache.get(&1); // 1 становится MRU, 2 — LRU
    //     cache.put(3, "c"); // должен вытеснить 2, а не 1
    //     assert_eq!(cache.get(&2), None);
    //     assert_eq!(cache.get(&1), Some(&"a"));
    //     assert_eq!(cache.get(&3), Some(&"c"));
    // }

    // #[test]
    // fn update_existing_key_refreshes_position() {
    //     let mut cache = LruCache::new(2);
    //     cache.put(1, "a");
    //     cache.put(2, "b");
    //     cache.put(1, "a-updated"); // обновление тоже должно двигать в MRU
    //     cache.put(3, "c"); // должен вытеснить 2
    //     assert_eq!(cache.get(&2), None);
    //     assert_eq!(cache.get(&1), Some(&"a-updated"));
    // }
}

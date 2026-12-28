use std::{borrow::Borrow, collections::HashMap, hash::Hash};

struct Node<K, V> {
    key: K,
    value: V,
    next: Option<usize>,
    prev: Option<usize>,
}

pub struct LRU<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl<K, V> LRU<K, V>
where
    K: Eq + Hash + Clone,
{
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
            head: None,
            tail: None,
        }
    }

    fn detach(&mut self, idx: usize) {
        let curr = &mut self.nodes[idx];
        let (next, prev) = (curr.next, curr.prev);
        curr.next = None;
        curr.prev = None;
        if let Some(next) = next {
            self.nodes[next].prev = prev;
        } else {
            self.tail = prev;
        }

        if let Some(prev) = prev {
            self.nodes[prev].next = next;
        } else {
            self.head = next;
        }
    }

    fn push_front(&mut self, idx: usize) {
        if let Some(head) = self.head {
            self.nodes[head].prev = Some(idx);
            self.nodes[idx].next = Some(head);
        } else {
            self.tail = Some(idx);
            self.nodes[idx].next = None;
        }
        self.nodes[idx].prev = None;
        self.head = Some(idx);
    }

    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if let Some(&idx) = self.map.get(key) {
            self.detach(idx);
            self.push_front(idx);

            Some(&self.nodes[idx].value)
        } else {
            None
        }
    }

    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if let Some(&idx) = self.map.get(key) {
            self.detach(idx);
            self.push_front(idx);

            Some(&mut self.nodes[idx].value)
        } else {
            None
        }
    }

    pub fn peek<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.map.get(key).map(|&idx| &self.nodes[idx].value)
    }

    pub fn put(&mut self, key: K, value: V) {
        if let Some(&idx) = self.map.get(&key) {
            self.detach(idx);
            self.push_front(idx);

            self.nodes[idx].value = value;
        } else if self.nodes.len() >= self.capacity {
            let Some(least_used_idx) = self.tail else {
                return;
            };
            self.detach(least_used_idx);

            self.map.remove(&self.nodes[least_used_idx].key);

            self.nodes[least_used_idx] = Node {
                key: key.clone(),
                value,
                next: None,
                prev: None,
            };

            self.push_front(least_used_idx);

            self.map.insert(key, least_used_idx);
        } else {
            self.nodes.push(Node {
                key: key.clone(),
                value,
                next: None,
                prev: None,
            });

            self.push_front(self.nodes.len() - 1);
            self.map.insert(key, self.nodes.len() - 1);
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_put_get_and_eviction() {
        let mut cache = LRU::new(2);
        assert!(cache.is_empty());
        assert_eq!(cache.capacity(), 2);

        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.len(), 2);
        assert!(!cache.is_empty());

        // Access 1 -> 2 becomes least recently used
        assert_eq!(cache.get(&1), Some(&10));

        // Insert 3 -> evicts 2
        cache.put(3, 30);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&2), None);
        assert_eq!(cache.get(&1), Some(&10));
        assert_eq!(cache.get(&3), Some(&30));

        // Insert 4 -> evicts 1 (since 3 was accessed more recently)
        cache.put(4, 40);
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&3), Some(&30));
        assert_eq!(cache.get(&4), Some(&40));
    }

    #[test]
    fn update_existing_key_refreshes_recency() {
        let mut cache = LRU::new(2);
        cache.put(1, "a");
        cache.put(2, "b");

        // Updating 1 should make 2 the LRU
        cache.put(1, "a_updated");
        assert_eq!(cache.len(), 2);

        cache.put(3, "c");
        assert_eq!(cache.get(&2), None);
        assert_eq!(cache.get(&1), Some(&"a_updated"));
        assert_eq!(cache.get(&3), Some(&"c"));
    }

    #[test]
    fn peek_does_not_refresh_and_get_mut_does() {
        let mut cache = LRU::new(2);
        cache.put(1, 100);
        cache.put(2, 200);

        // peek(1) should NOT refresh 1 -> 1 stays LRU
        assert_eq!(cache.peek(&1), Some(&100));
        cache.put(3, 300);
        assert_eq!(cache.peek(&1), None);
        assert_eq!(cache.peek(&2), Some(&200));

        // get_mut(2) SHOULD refresh 2 and mutate it in place
        if let Some(v) = cache.get_mut(&2) {
            *v += 50;
        }
        cache.put(4, 400); // evicts 3, keeps 2
        assert_eq!(cache.peek(&3), None);
        assert_eq!(cache.peek(&2), Some(&250));
        assert_eq!(cache.peek(&4), Some(&400));
    }

    #[test]
    fn capacity_zero_and_one() {
        let mut zero = LRU::new(0);
        zero.put(1, 10);
        assert!(zero.is_empty());
        assert_eq!(zero.get(&1), None);

        let mut one = LRU::new(1);
        one.put(1, 10);
        assert_eq!(one.get(&1), Some(&10));
        one.put(2, 20);
        assert_eq!(one.len(), 1);
        assert_eq!(one.get(&1), None);
        assert_eq!(one.get(&2), Some(&20));
        one.put(2, 25);
        assert_eq!(one.get(&2), Some(&25));
    }

    #[test]
    fn string_keys_with_borrowed_str_lookups() {
        let mut cache = LRU::<String, i32>::new(2);
        cache.put(String::from("alpha"), 1);
        cache.put(String::from("beta"), 2);

        assert_eq!(cache.get("alpha"), Some(&1));
        assert_eq!(cache.peek("beta"), Some(&2));

        if let Some(v) = cache.get_mut("beta") {
            *v = 20;
        }
        cache.put(String::from("gamma"), 3); // evicts "alpha"
        assert_eq!(cache.get("alpha"), None);
        assert_eq!(cache.get("beta"), Some(&20));
        assert_eq!(cache.get("gamma"), Some(&3));
    }

    #[test]
    fn matches_naive_reference_on_random_ops() {
        let cap = 5;
        let mut cache = LRU::new(cap);
        // Front = most recently used, back = least recently used
        let mut naive: Vec<(u64, u64)> = Vec::new();

        let mut state = 0xDEAD_BEEF_1234_5678_u64;
        let mut next_u64 = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };

        for step in 0..500_u64 {
            let key = next_u64() % 10;
            match next_u64() % 3 {
                0 => {
                    // get
                    let expected = if let Some(pos) = naive.iter().position(|&(k, _)| k == key) {
                        let entry = naive.remove(pos);
                        naive.insert(0, entry);
                        Some(entry.1)
                    } else {
                        None
                    };
                    assert_eq!(cache.get(&key).copied(), expected, "get mismatch at step {step}");
                }
                1 => {
                    // put
                    let val = step;
                    if let Some(pos) = naive.iter().position(|&(k, _)| k == key) {
                        naive.remove(pos);
                    } else if naive.len() == cap {
                        naive.pop();
                    }
                    naive.insert(0, (key, val));
                    cache.put(key, val);
                }
                _ => {
                    // peek
                    let expected = naive.iter().find(|&&(k, _)| k == key).map(|&(_, v)| v);
                    assert_eq!(cache.peek(&key).copied(), expected, "peek mismatch at step {step}");
                }
            }
            assert_eq!(cache.len(), naive.len());
        }
    }
}

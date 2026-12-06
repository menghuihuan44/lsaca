// HashMap<K, V>: hash map with i64, u64, isize, usize, bool, char or String keys.
//
// The compiler knows HashMap as a builtin type; this marker struct only claims
// the name for the standard library. The methods below are inherent impls
// backed by extern intrinsics: codegen expands them inline and the legacy
// compiler fallback table no longer participates for these names.
//
// get and get_mut are borrowed lookups since 2.2: they take `key: &K` and
// return Option<&V> / Option<&mut V>, so neither the key is copied nor the
// value cloned. The returned reference points into the map's storage and keeps
// the map borrow live (v2.2 Phase C borrowed accessors).
//
// get_with stays on the compiler fallback table: only the compiler knows which
// value types can be cloned, and it reports E0277 for values with drop glue
// (use get_with instead). Keeping it there preserves that diagnostic and its
// wording.
//
// Since 2.3 keys(), values(), iter() and iter_mut() are borrowing iterator
// sugar provided by the compiler (see stdlib/src/iter.ls): keys() yields &K,
// values() yields &V and iter() yields (&K, &V) pairs, so none of them clones.
// HashMap::from(Vec<(K, V)>) builds a map from owned pairs.
//
// Since 2.1.0 len() returns usize like the other collection lengths.
//
// contains_key and remove also stay on the compiler fallback table: in 2.0 their
// key parameter is copied (pinned v1.7 semantics) and a generic stdlib method
// cannot express "K: Clone". A by-reference lookup API is planned for a later
// version; the __map_contains_key/__map_remove intrinsics below are declared
// for that migration and are currently unused.

pub struct HashMap<K, V> {
    internal: (),
}

pub extern fn __map_new<K, V>() -> HashMap<K, V>;
pub extern fn __map_insert<K, V>(table: &mut HashMap<K, V>, key: K, value: V) -> Option<V>;
pub extern fn __map_contains_key<K, V>(table: &HashMap<K, V>, key: K) -> bool;
pub extern fn __map_remove<K, V>(table: &mut HashMap<K, V>, key: K) -> Option<V>;
pub extern fn __map_len<K, V>(table: &HashMap<K, V>) -> i64;
pub extern fn __map_is_empty<K, V>(table: &HashMap<K, V>) -> bool;
pub extern fn __map_clear<K, V>(table: &mut HashMap<K, V>);
pub extern fn __map_keys<K, V>(table: &HashMap<K, V>) -> Vec<K>;

// v2.2 Phase C borrowed-lookup intrinsics: return a reference to the stored
// value, or None when the key is absent. The pointer is valid until the map is
// mutated (insert/remove/clear); the borrow checker ties it to the table borrow.
// The lookup key is passed by value because the return-elision rule only
// attributes the returned reference when the function has exactly one
// reference parameter (lifetime annotations are not part of the language);
// the wrapper clones the caller's &K, which is a COW retain for String keys.
// The intrinsic consumes the key and must release it after the lookup.
pub extern fn __map_get_ref<K, V>(table: &HashMap<K, V>, key: K) -> Option<&V>;
pub extern fn __map_get_mut<K, V>(table: &mut HashMap<K, V>, key: K) -> Option<&mut V>;

// Entry idioms (2.4): a borrowed Entry value arrived in v2.8 (RFC 0008). The
// language has no generic methods, so the lazy form takes a function value
// (fn() -> V) rather than a generic F: Fn() -> V; ordinary closures and
// function names both have this type. The value is computed only when the key
// is absent. Insert may grow and rehash the table, so every path looks the key
// up again after a possible insert and never holds a reference across insert.
//
// Entry takes `&mut self` on every method instead of consuming `self`: a
// consuming method cannot return a `&mut` borrowed from the receiver in the
// current borrow checker (E0596), so `or_insert` is a `&mut self` method. The
// key is owned by the Entry; the map borrow stays live until the Entry's last
// use.

/// A borrowed view of one map slot (v2.8, RFC 0008).
///
/// The Entry owns the lookup key and borrows the map mutably. It is created by
/// `HashMap::entry` and offers `key`, `or_insert`, `or_insert_with` and
/// `and_modify`. Methods take `&mut self` rather than consuming the Entry, so
/// the entry can be reused after `and_modify`.
pub struct Entry<'a, K, V> {
    map: &'a mut HashMap<K, V>,
    key: K,
}

impl<'a, K, V> Entry<'a, K, V> {
    pub fn key(&self) -> &K {
        return &self.key;
    }

    /// Returns the stored value, inserting `default` when the key is absent.
    pub fn or_insert(&mut self, default: V) -> &mut V {
        return self.map.get_or_insert(self.key.clone(), default);
    }

    /// Returns the stored value, inserting `f()` when the key is absent.
    pub fn or_insert_with(&mut self, f: fn() -> V) -> &mut V {
        return self.map.get_or_insert_with(self.key.clone(), f);
    }

    /// Applies `f` to the stored value when the key is present and returns the
    /// Entry so calls can be chained. The value is not inserted by this call.
    pub fn and_modify(&mut self, f: fn(&mut V)) -> &mut Entry<'a, K, V> {
        match self.map.get_mut(&self.key) {
            Some(value) => f(value),
            None => {}
        }
        return self;
    }
}

impl<K, V> HashMap<K, V> {
    pub fn new() -> HashMap<K, V> {
        return __map_new::<K, V>();
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        return __map_insert(self, key, value);
    }

    pub fn len(&self) -> usize {
        return __map_len(self) as usize;
    }

    pub fn is_empty(&self) -> bool {
        return __map_is_empty(self);
    }

    /// Returns a shared reference to the value stored for `key`, or None when
    /// the key is absent (v2.2 borrowed lookups).
    pub fn get(&self, key: &K) -> Option<&V> {
        let lookup_key: K = key.clone();
        return __map_get_ref(self, lookup_key);
    }

    /// Returns a mutable reference to the value stored for `key`, or None when
    /// the key is absent (v2.2 borrowed lookups).
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let lookup_key: K = key.clone();
        return __map_get_mut(self, lookup_key);
    }

    /// Returns a mutable reference to the value stored for `key`, inserting
    /// `default` when the key is absent (2.4 entry idiom). The key is cloned
    /// for the lookup and for a possible insert; the reference is looked up
    /// again after the insert because growing the table rehashes it.
    pub fn get_or_insert(&mut self, key: K, default: V) -> &mut V {
        if self.contains_key(key.clone()) {
            return self.get_mut(&key).unwrap();
        }
        self.insert(key.clone(), default);
        return self.get_mut(&key).unwrap();
    }

    /// Returns a mutable reference to the value stored for `key`, inserting
    /// the result of `f` when the key is absent (2.4 entry idiom).
    ///
    /// `f` is called only on the absent path. The language has no generic
    /// methods, so the parameter type is the language's function value type
    /// `fn() -> V`; ordinary closures and named functions both have that type.
    /// The reference is looked up again after the insert because growing the
    /// table rehashes it.
    pub fn get_or_insert_with(&mut self, key: K, f: fn() -> V) -> &mut V {
        if self.contains_key(key.clone()) {
            return self.get_mut(&key).unwrap();
        }
        let value: V = f();
        self.insert(key.clone(), value);
        return self.get_mut(&key).unwrap();
    }

    /// Returns the Entry for `key`, inserting nothing yet (v2.8).
    pub fn entry(&mut self, key: K) -> Entry<K, V> {
        return Entry { map: self, key };
    }

    pub fn clear(&mut self) {
        __map_clear(self);
    }

    /// Builds a map from owned (key, value) pairs. A repeated key keeps the
    /// value from the last pair, the same as inserting the pairs in order.
    pub fn from(pairs: Vec<(K, V)>) -> HashMap<K, V> {
        let mut table: HashMap<K, V> = HashMap::new();
        for (key, value) in pairs {
            table.insert(key, value);
        }
        return table;
    }
}

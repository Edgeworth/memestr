use std::borrow::Borrow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, Index};
use std::str::FromStr;

#[cfg(feature = "serde")]
use serde::de::{self, Visitor};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StrNError {
    #[error("string is too long ({len} > {max})")]
    TooLong { len: usize, max: usize },
    #[error("string contains NUL byte")]
    ContainsNul,
    #[error("invalid UTF-8")]
    InvalidUtf8,
}

#[must_use]
#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub struct StrN<const N: usize> {
    data: [u8; N],
}

impl<const N: usize> StrN<N> {
    pub const fn empty() -> Self {
        Self { data: [0; N] }
    }

    pub const fn from_array(s: [u8; N]) -> crate::Result<Self> {
        Self::from_bytes(&s)
    }

    pub const fn from_bytes(s: &[u8]) -> crate::Result<Self> {
        if s.len() > N {
            return Err(StrNError::TooLong { len: s.len(), max: N });
        }
        let mut data = [0; N];
        let mut i = 0;
        while i < s.len() {
            if s[i] == 0 {
                return Err(StrNError::ContainsNul);
            }
            data[i] = s[i];
            i += 1;
        }
        if std::str::from_utf8(s).is_err() {
            return Err(StrNError::InvalidUtf8);
        }
        Ok(Self { data })
    }

    pub const fn from_literal(s: &'static str) -> crate::Result<Self> {
        Self::from_bytes(s.as_bytes())
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        N == 0 || self.data[0] == 0
    }

    #[must_use]
    pub const fn max_size() -> usize {
        N
    }

    #[must_use]
    pub const fn byte_at(&self, i: usize) -> u8 {
        self.data[i]
    }

    pub const fn to_ascii_lowercase(mut self) -> Self {
        self.data.make_ascii_lowercase();
        self
    }

    pub const fn to_ascii_uppercase(mut self) -> Self {
        self.data.make_ascii_uppercase();
        self
    }

    #[must_use]
    pub const fn starts_with<const M: usize>(&self, s: StrN<M>) -> bool {
        let prefix_len = s.len();
        let self_len = self.len();
        if prefix_len > self_len {
            return false;
        }
        let mut i = 0;
        while i < prefix_len {
            if self.byte_at(i) != s.byte_at(i) {
                return false;
            }
            i += 1;
        }
        true
    }

    #[must_use]
    pub const fn ends_with<const M: usize>(&self, s: StrN<M>) -> bool {
        let suffix_len = s.len();
        let self_len = self.len();
        if suffix_len > self_len {
            return false;
        }
        let start = self_len - suffix_len;
        let mut i = 0;
        while i < suffix_len {
            if self.byte_at(start + i) != s.byte_at(i) {
                return false;
            }
            i += 1;
        }
        true
    }

    #[must_use]
    pub const fn contains_ascii(&self, c: u8) -> bool {
        let mut i = 0;
        while i < N {
            if self.byte_at(i) == 0 {
                return false;
            }
            if self.byte_at(i) == c {
                return true;
            }
            i += 1;
        }
        false
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        let mut len = 0;
        while len < N {
            if self.data[len] == 0 {
                break;
            }
            len += 1;
        }
        len
    }

    #[must_use]
    pub const fn as_str(&self) -> &str {
        match std::str::from_utf8(self.data.split_at(self.len()).0) {
            Ok(s) => s,
            Err(_) => unreachable!(), // UTF-8 validity is guaranteed by constructors.
        }
    }

    #[must_use]
    pub fn to_vec(&self) -> Vec<u8> {
        self.data[..self.len()].to_vec()
    }
}

impl<const N: usize> Hash for StrN<N> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl<const N: usize> fmt::Display for StrN<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const N: usize> Default for StrN<N> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<const N: usize> fmt::Debug for StrN<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl<const N: usize> AsRef<[u8; N]> for StrN<N> {
    fn as_ref(&self) -> &[u8; N] {
        &self.data
    }
}

impl<const N: usize> AsRef<[u8]> for StrN<N> {
    fn as_ref(&self) -> &[u8] {
        &self.data[..self.len()]
    }
}

impl<const N: usize> From<StrN<N>> for String {
    fn from(v: StrN<N>) -> Self {
        v.as_str().to_owned()
    }
}

impl<const N: usize> FromStr for StrN<N> {
    type Err = StrNError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_bytes(s.as_bytes())
    }
}

impl<const N: usize> Index<usize> for StrN<N> {
    type Output = u8;

    fn index(&self, i: usize) -> &Self::Output {
        &self.data[i]
    }
}

impl<const N: usize> AsRef<str> for StrN<N> {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<const N: usize> Deref for StrN<N> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl<const N: usize> Borrow<str> for StrN<N> {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl<const N: usize> PartialEq<&str> for StrN<N> {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl<const N: usize> PartialEq<StrN<N>> for &str {
    fn eq(&self, other: &StrN<N>) -> bool {
        *self == other.as_str()
    }
}

impl<const N: usize> TryFrom<&str> for StrN<N> {
    type Error = StrNError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::from_bytes(s.as_bytes())
    }
}

impl<const N: usize> TryFrom<&[u8]> for StrN<N> {
    type Error = StrNError;

    fn try_from(s: &[u8]) -> Result<Self, Self::Error> {
        Self::from_bytes(s)
    }
}

#[cfg(feature = "serde")]
impl<'de, const N: usize> Deserialize<'de> for StrN<N> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct StrVisitor<const N: usize>;

        impl<const N: usize> Visitor<'_> for StrVisitor<N> {
            type Value = StrN<N>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a UTF-8 string")
            }

            fn visit_str<E>(self, v: &str) -> Result<StrN<N>, E>
            where
                E: de::Error,
            {
                v.parse().map_err(E::custom)
            }
        }

        d.deserialize_str(StrVisitor)
    }
}

#[cfg(feature = "serde")]
impl<const N: usize> Serialize for StrN<N> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::hash::{DefaultHasher, Hash, Hasher};

    use pretty_assertions::assert_eq;

    use super::*;
    use crate::{s8, s23};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn hash_of<T: Hash>(v: &T) -> u64 {
        let mut h = DefaultHasher::new();
        v.hash(&mut h);
        h.finish()
    }

    #[test]
    fn from_bytes_and_constructors() -> TestResult {
        // Valid constructions
        assert_eq!("hello", StrN::<8>::from_bytes(b"hello")?.as_str());
        assert_eq!("hello", StrN::<8>::from_literal("hello")?.as_str());
        assert_eq!("abcd", StrN::<4>::from_array(*b"abcd")?.as_str());
        let v: StrN<8> = "hello".parse()?;
        assert_eq!("hello", v.as_str());
        assert_eq!("hello", StrN::<8>::try_from("hello")?.as_str());
        assert_eq!("hello", StrN::<8>::try_from(b"hello".as_slice())?.as_str());

        // Rejections
        assert!(matches!(StrN::<8>::from_bytes(b"123456789"), Err(StrNError::TooLong { .. })));
        assert!(matches!(StrN::<8>::from_bytes(&[0xff]), Err(StrNError::InvalidUtf8)));
        assert!(matches!(StrN::<8>::from_bytes(&[b'a', 0, b'b']), Err(StrNError::ContainsNul)));
        assert!(matches!(StrN::<8>::from_literal("ab\0cd"), Err(StrNError::ContainsNul)));
        assert!(matches!(
            StrN::<4>::from_array([b'a', 0, b'b', b'c']),
            Err(StrNError::ContainsNul)
        ));
        Ok(())
    }

    #[test]
    fn empty_and_default() {
        assert!(StrN::<23>::empty().is_empty());
        assert!(StrN::<8>::default().is_empty());
        assert_eq!(StrN::<23>::empty(), StrN::<23>::default());
        assert_eq!("", StrN::<8>::empty().as_str());
    }

    #[test]
    fn n0_edge_case() -> TestResult {
        let v = StrN::<0>::empty();
        assert!(v.is_empty());
        assert_eq!("", v.as_str());
        assert_eq!(0, v.len());
        assert_eq!(StrN::<0>::from_literal("")?, v);
        Ok(())
    }

    #[test]
    fn len_and_max_size() {
        assert_eq!(0, StrN::<23>::empty().len());
        assert_eq!(3, s23("abc").len());
        assert_eq!(23, s23("abcdefghijklmnopqrstuvw").len());
        assert_eq!(0, StrN::<0>::max_size());
        assert_eq!(8, StrN::<8>::max_size());
    }

    #[test]
    fn byte_at_and_index() {
        let s = s23("abcdefgh");
        for i in 0..8 {
            assert_eq!(b"abcdefgh"[i], s.byte_at(i));
            assert_eq!(b"abcdefgh"[i], s[i]);
        }
    }

    #[test]
    fn ascii_case_conversion() {
        assert_eq!("asdf", s23("ASDF").to_ascii_lowercase().as_str());
        assert_eq!("ASDF", s23("asdf").to_ascii_uppercase().as_str());
        assert_eq!("hello123", s23("HELLO123").to_ascii_lowercase().as_str());
    }

    #[test]
    fn starts_with_variants() {
        assert!(s23("abcdef").starts_with(s23("abc")));
        assert!(s23("abcdef").starts_with(s8("abc")));
        assert!(s8("abcdefgh").starts_with(s23("abc")));
        assert!(!s23("ab").starts_with(s23("abc")));
        assert!(!s23("ab").starts_with(s8("abc")));
        assert!(s23("abcdef").starts_with(StrN::<23>::empty()));
        assert!(StrN::<23>::empty().starts_with(StrN::<23>::empty()));
    }

    #[test]
    fn ends_with_variants() {
        assert!(s23("abcdef").ends_with(s23("def")));
        assert!(s23("abcdef").ends_with(s8("def")));
        assert!(s8("abcdefgh").ends_with(s23("fgh")));
        assert!(!s23("ab").ends_with(s23("abc")));
        assert!(!s23("ab").ends_with(s8("abc")));
        assert!(s23("abcdef").ends_with(StrN::<23>::empty()));
        assert!(StrN::<23>::empty().ends_with(StrN::<23>::empty()));
        assert!(s23("abc").ends_with(s23("abc"))); // exact match
        assert!(!s23("abcdef").ends_with(s23("abc"))); // prefix, not suffix
    }

    #[test]
    fn contains_ascii_variants() {
        assert!(s23("abcdef").contains_ascii(b'a'));
        assert!(s23("abcdef").contains_ascii(b'f'));
        assert!(!s23("abcdef").contains_ascii(b'z'));
        assert!(!StrN::<23>::empty().contains_ascii(b'a'));
        assert!(!s23("abcdef").contains_ascii(0)); // NUL byte not found
    }

    #[test]
    fn conversions() {
        assert_eq!("hello", String::from(s23("hello")));
        assert_eq!(b"abc".to_vec(), s23("abc").to_vec());
        assert_eq!(Vec::<u8>::new(), StrN::<23>::empty().to_vec());
        let v = s23("hello");
        assert_eq!("hello", v);
        let s: &str = v.as_ref();
        assert_eq!("hello", s);
        let s: &str = &v;
        assert_eq!("hello", s);
    }

    #[test]
    fn as_str_full_capacity() -> TestResult {
        assert_eq!("abcd", StrN::<4>::from_literal("abcd")?.as_str());
        Ok(())
    }

    #[test]
    fn borrow_with_hashmap() -> TestResult {
        let mut map: HashMap<StrN<8>, i32> = HashMap::new();
        map.insert("key".parse()?, 42);
        assert_eq!(Some(&42), map.get("key"));
        Ok(())
    }

    #[test]
    fn hash_eq_consistency() {
        let a = s23("hello");
        let b = s23("hello");
        let c = s23("world");
        assert_eq!(a, b);
        assert_eq!(hash_of(&a), hash_of(&b));
        assert_ne!(a, c);
        // HashSet lookup
        let mut set: HashSet<StrN<23>> = HashSet::new();
        set.insert(s23("abc"));
        assert!(set.contains(&s23("abc")));
        assert!(!set.contains(&s23("abcd")));
    }

    #[test]
    fn ord_consistency() {
        assert!(s23("aaa") < s23("aab"));
        assert!(s23("aaa") < s23("aaaa"));
        assert!(StrN::<23>::empty() < s23("a"));
    }

    #[test]
    fn partial_eq_str() {
        assert!(s23("hello") == "hello");
        assert!("hello" == s23("hello"));
        assert!(s23("hello") != "world");
        assert!("world" != s23("hello"));
        let empty: &str = "";
        assert!(StrN::<23>::empty() == empty);
        assert!(empty == StrN::<23>::empty());
    }

    #[test]
    fn display_and_debug() {
        assert_eq!("hello", format!("{}", s23("hello")));
        assert_eq!("hello", format!("{:?}", s23("hello")));
    }

    #[test]
    fn multibyte_utf8() -> TestResult {
        let v = StrN::<16>::from_literal("héllo")?;
        assert_eq!("héllo", v.as_str());
        assert_eq!(6, v.len()); // 'é' is 2 bytes

        let emoji = StrN::<8>::from_literal("hi👋")?;
        assert_eq!("hi👋", emoji.as_str());
        assert_eq!(6, emoji.len()); // 👋 is 4 bytes

        let jp = StrN::<16>::from_literal("日本語")?;
        assert_eq!("日本語", jp.as_str());
        assert_eq!(9, jp.len()); // 3 chars × 3 bytes
        Ok(())
    }

    #[test]
    #[cfg(feature = "serde")]
    fn serde_roundtrip() -> TestResult {
        let v = s23("abc");
        let json = serde_json::to_string(&v)?;
        assert_eq!("\"abc\"", json);
        let roundtrip: StrN<23> = serde_json::from_str(&json)?;
        assert_eq!(v, roundtrip);

        // Multibyte
        let v = s23("日本語");
        let json = serde_json::to_string(&v)?;
        let roundtrip: StrN<23> = serde_json::from_str(&json)?;
        assert_eq!(v, roundtrip);

        // Rejection
        assert!(serde_json::from_str::<StrN<2>>("\"abc\"").is_err());
        Ok(())
    }
}

//! Expanded words with the origin of each byte (XCU 2.6).

/// Where a byte of a [`Field`] came from. Field splitting and pattern matching read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    /// From quotes or a backslash: never split, never a pattern character.
    Quoted,

    /// Unquoted text from the source: never split, can be a pattern character.
    Literal,
}

/// An expanded field: bytes, the origin of each byte, and whether the word had a quoted part.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Field {
    bytes: Vec<u8>,
    origin: Vec<Origin>,
    quoted_part: bool,
}

impl Field {
    /// Appends `bytes`, each with the origin `origin`.
    pub(crate) fn push(&mut self, bytes: &[u8], origin: Origin) {
        self.bytes.extend_from_slice(bytes);
        self.origin.resize(self.bytes.len(), origin);
        if origin == Origin::Quoted {
            self.quoted_part = true;
        }
    }

    /// Marks that the word had a quoted part, also when the part gave no byte (`""`).
    pub(crate) fn mark_quoted(&mut self) {
        self.quoted_part = true;
    }

    /// The bytes and their origins.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "field splitting and pattern matching read the origins"
        )
    )]
    pub(crate) fn parts(&self) -> (&[u8], &[Origin]) {
        (&self.bytes, &self.origin)
    }

    /// True when the word had a quoted part. Such a word gives a field even when it is empty.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "field splitting keeps or drops empty fields by this"
        )
    )]
    pub(crate) const fn has_quoted_part(&self) -> bool {
        self.quoted_part
    }

    /// Quote removal (XCU 2.6.7): the bytes without their origins.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, Origin};

    #[test]
    fn push_gives_each_byte_its_origin() {
        let mut field = Field::default();
        field.push(b"ab", Origin::Literal);
        field.push(b"c", Origin::Quoted);
        field.push(b"", Origin::Literal);
        field.push(b"d", Origin::Literal);
        let (bytes, origin) = field.parts();
        assert_eq!(bytes, b"abcd", "bytes in push order");
        assert_eq!(
            origin,
            [
                Origin::Literal,
                Origin::Literal,
                Origin::Quoted,
                Origin::Literal
            ],
            "one origin for each byte"
        );
    }

    #[test]
    fn literal_text_is_not_a_quoted_part() {
        let mut field = Field::default();
        field.push(b"a", Origin::Literal);
        assert!(!field.has_quoted_part(), "literal text only");
    }

    #[test]
    fn quoted_text_is_a_quoted_part() {
        let mut field = Field::default();
        field.push(b"a", Origin::Literal);
        field.push(b"b", Origin::Quoted);
        assert!(field.has_quoted_part(), "quoted byte");
    }

    #[test]
    fn empty_quotes_are_a_quoted_part() {
        let mut field = Field::default();
        field.mark_quoted();
        assert!(field.has_quoted_part(), "\"\" counts as a quoted part");
        assert!(field.into_bytes().is_empty(), "and gives no byte");
    }

    #[test]
    fn quote_removal_keeps_the_bytes() {
        let mut field = Field::default();
        field.push(b"x", Origin::Quoted);
        field.push(b"y", Origin::Literal);
        assert_eq!(field.into_bytes(), b"xy", "bytes after quote removal");
    }
}

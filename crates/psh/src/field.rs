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
        expect(dead_code, reason = "field splitting and pattern matching read the origins")
    )]
    pub(crate) fn parts(&self) -> (&[u8], &[Origin]) {
        (&self.bytes, &self.origin)
    }

    /// True when the word had a quoted part. Such a word gives a field even when it is empty.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "field splitting keeps or drops empty fields by this")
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
mod tests;

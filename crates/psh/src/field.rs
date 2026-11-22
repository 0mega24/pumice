//! Expanded words with the origin of each byte (XCU 2.6).

/// Where a byte of a [`Field`] came from. Field splitting and pattern matching read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    /// From quotes or a backslash: never split, never a pattern character.
    Quoted,

    /// Unquoted text from the source: never split, can be a pattern character.
    Literal,

    /// From an unquoted expansion: split, can be a pattern character.
    Expanded,
}

/// An expanded field: bytes, the origin of each byte, and whether the word had a quoted part.
/// `empty_quoted` has the byte offsets of the quoted parts that gave no byte (`""`), so that
/// field splitting knows which of the new fields they belong to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Field {
    bytes: Vec<u8>,
    origin: Vec<Origin>,
    quoted_part: bool,
    empty_quoted: Vec<usize>,
}

impl Field {
    /// Appends `bytes`, each with the origin `origin`.
    pub(crate) fn push(&mut self, bytes: &[u8], origin: Origin) {
        self.bytes.extend_from_slice(bytes);
        self.origin.resize(self.bytes.len(), origin);
        if origin == Origin::Quoted {
            self.quoted_part = true;
            if bytes.is_empty() {
                self.empty_quoted.push(self.bytes.len());
            }
        }
    }

    /// Marks that the word had a quoted part, also when the part gave no byte (`""`).
    pub(crate) fn mark_quoted(&mut self) {
        self.quoted_part = true;
        self.empty_quoted.push(self.bytes.len());
    }

    /// The bytes and their origins.
    pub(crate) fn parts(&self) -> (&[u8], &[Origin]) {
        (&self.bytes, &self.origin)
    }

    /// True when the word had a quoted part. Such a word gives a field even when it is empty.
    pub(crate) const fn has_quoted_part(&self) -> bool {
        self.quoted_part
    }

    /// Field splitting (XCU 2.6.5): only `Expanded` bytes in `ifs` separate fields. White space in
    /// `ifs` is dropped at the ends and a run of it is one separator; a non-white-space byte ends a
    /// field, together with the white space around it. A field with no byte and no quoted part gives
    /// nothing, but an empty field between two non-white-space separators stays. The new fields
    /// keep the origins of their bytes.
    pub(crate) fn split(&self, ifs: &[u8]) -> Vec<Self> {
        let mut fields = Vec::new();
        let mut current = Self::default();
        let mut marks = self.empty_quoted.iter().peekable();
        // True when white space just ended a field: a non-white-space separator after it is part
        // of the same separator.
        let mut after_space = false;
        for (index, (&byte, &origin)) in self.bytes.iter().zip(&self.origin).enumerate() {
            while marks.next_if(|&&at| at <= index).is_some() {
                current.quoted_part = true;
            }
            if origin != Origin::Expanded || !ifs.contains(&byte) {
                current.push(&[byte], origin);
                after_space = false;
            } else if matches!(byte, b' ' | b'\t' | b'\n') {
                if current.has_content() {
                    fields.push(std::mem::take(&mut current));
                    after_space = true;
                }
            } else if after_space {
                after_space = false;
            } else {
                current.mark_quoted(); // keeps the empty field
                fields.push(std::mem::take(&mut current));
            }
        }
        if marks.next().is_some() {
            current.quoted_part = true;
        }
        if current.has_content() {
            fields.push(current);
        }
        fields
    }

    /// True when the field has a byte or a quoted part, so it is a field and not nothing.
    const fn has_content(&self) -> bool {
        !self.bytes.is_empty() || self.has_quoted_part()
    }

    /// Quote removal (XCU 2.6.7): the bytes without their origins.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// Appends `word`, the expansion of the word of `${v-word}`: unquoted bytes get the origin
    /// `Expanded`, so that field splitting reads them later. With `quoted`, all bytes are `Quoted`.
    pub(crate) fn append_word(&mut self, word: &Self, quoted: bool) {
        let base = self.bytes.len();
        self.bytes.extend_from_slice(&word.bytes);
        self.origin.extend(word.origin.iter().map(|&o| {
            if quoted || o == Origin::Quoted { Origin::Quoted } else { Origin::Expanded }
        }));
        self.quoted_part |= word.quoted_part;
        self.empty_quoted.extend(word.empty_quoted.iter().map(|at| base + at));
    }
}

#[cfg(test)]
mod tests;

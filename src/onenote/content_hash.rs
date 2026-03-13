use std::fmt;

/// A SHA-256 content hash computed from an object's property data.
///
/// This provides a stable, content-based fingerprint for each parsed object.
/// Unlike ExGuid identifiers, content hashes remain stable across parses even
/// when OneNote reorganizes its internal storage and CompactId-to-ExGuid
/// mappings shift.
///
/// The hash is computed from canonical (sorted by property ID) parsed property
/// values rather than raw PropertySet bytes. This makes it immune to property
/// reordering that occurs when OneNote re-serializes object groups on save.
/// Timestamp properties (creation time, last modified, etc.) are excluded since
/// they change when OneNote re-serializes even unmodified objects.
///
/// For objects that carry file data (images, embedded files), the file data
/// bytes are also included in the hash.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentHash([u8; 32]);

impl ContentHash {
    pub(crate) fn new(bytes: [u8; 32]) -> Self {
        ContentHash(bytes)
    }

    /// Returns the raw 32-byte SHA-256 hash.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{:02x}", byte)?;
        }
        Ok(())
    }
}

impl fmt::Debug for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ContentHash({})", self)
    }
}

#[cfg(test)]
mod tests {
    use super::ContentHash;

    #[test]
    fn test_display_formatting() {
        let hash = ContentHash([
            0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f, 0x60, 0x71, 0x82, 0x93, 0xa4, 0xb5, 0xc6,
            0xd7, 0xe8, 0xf9, 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99,
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
        ]);
        assert_eq!(
            hash.to_string(),
            "0a1b2c3d4e5f60718293a4b5c6d7e8f900112233445566778899aabbccddeeff"
        );
    }

    #[test]
    fn test_debug_formatting() {
        let hash = ContentHash([0; 32]);
        assert_eq!(
            format!("{:?}", hash),
            "ContentHash(0000000000000000000000000000000000000000000000000000000000000000)"
        );
    }
}

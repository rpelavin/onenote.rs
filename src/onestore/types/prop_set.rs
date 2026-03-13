use crate::Reader;
use crate::errors::Result;
use crate::onestore::types::property::{PropertyId, PropertyValue};
use std::collections::HashMap;

/// A property set.
///
/// See [\[MS-ONESTORE\] 2.6.7].
///
/// [\[MS-ONESTORE\] 2.6.7]: https://docs.microsoft.com/en-us/openspecs/office_file_formats/ms-onestore/88a64c18-f815-4ebc-8590-ddd432024ab9
#[derive(Debug, Clone)]
pub(crate) struct PropertySet {
    values: HashMap<u32, (usize, PropertyValue)>,
}

impl PropertySet {
    pub(crate) fn parse(reader: Reader) -> Result<PropertySet> {
        let count = reader.get_u16()?;

        let property_ids: Vec<_> = (0..count)
            .map(|_| PropertyId::parse(reader))
            .collect::<Result<_>>()?;

        let values = property_ids
            .into_iter()
            .enumerate()
            .map(|(idx, id)| Ok((id.id(), (idx, PropertyValue::parse(id, reader)?))))
            .collect::<Result<_>>()?;

        Ok(PropertySet { values })
    }

    pub(crate) fn get(&self, id: PropertyId) -> Option<&PropertyValue> {
        self.values.get(&id.id()).map(|(_, value)| value)
    }

    pub(crate) fn index(&self, id: PropertyId) -> Option<usize> {
        self.values.get(&id.id()).map(|(index, _)| index).copied()
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &PropertyValue> {
        self.values.values().map(|(_, value)| value)
    }

    pub(crate) fn values_with_index(&self) -> impl Iterator<Item = &(usize, PropertyValue)> {
        self.values.values()
    }

    /// Appends a canonical byte representation of this property set to a buffer.
    ///
    /// Properties are sorted by their 26-bit identifier to produce a
    /// deterministic output regardless of serialization order in the file.
    /// Timestamp properties are excluded since they change when OneNote
    /// re-serializes object groups even for unmodified content.
    pub(crate) fn append_canonical_bytes(&self, buf: &mut Vec<u8>) {
        let mut entries: Vec<_> = self.values.iter().collect();
        entries.sort_by_key(|(id, _)| *id);

        for (id, (_, value)) in entries {
            if is_excluded_property(*id) {
                continue;
            }
            buf.extend_from_slice(&id.to_le_bytes());
            value.append_canonical_bytes(buf);
        }
    }
}

/// Property IDs (26-bit, after masking with 0x3FFFFFF) that are excluded from
/// the content hash because they change across re-serializations of unchanged
/// content.
fn is_excluded_property(id: u32) -> bool {
    matches!(
        id,
        0x1D09  // CreationTimeStamp
        | 0x1D7A // LastModifiedTime
        | 0x1D77 // LastModifiedTimeStamp
        | 0x1C65 // TopologyCreationTimeStamp
        | 0x346E // NoteTagCreated
        | 0x346F // NoteTagCompleted
        | 0x346B // TaskTagDueDat
    )
}

//! One bounded parser for the legacy on-disk framing and entry table.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
use sha2::{Digest, Sha256};

pub(super) struct Index {
    pub entries: HashMap<String, ArchiveEntry>,
    pub metadata: Option<ArchiveMetadata>,
    pub length: u64,
    pub data_start: u64,
    pub table_start: u64,
    #[cfg(not(target_arch = "wasm32"))]
    digest: [u8; 32],
}

pub(super) fn valid_key(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= MAX_ARCHIVE_PATH_BYTES
        && !path.chars().any(char::is_control)
        && !path.contains(['\\', ':'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn bytes<const N: usize>(reader: &mut impl Read) -> Result<[u8; N], ArchiveError> {
    let mut bytes = [0; N];
    reader.read_exact(&mut bytes).map_err(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            ArchiveError::InvalidFormat
        } else {
            e.into()
        }
    })?;
    Ok(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
fn hash_region(
    reader: &mut (impl Read + Seek),
    start: u64,
    length: u64,
    hash: &mut Sha256,
) -> Result<(), ArchiveError> {
    reader.seek(io::SeekFrom::Start(start))?;
    let mut remaining = length;
    let mut buffer = [0; 8192];
    while remaining > 0 {
        let count = remaining.min(buffer.len() as u64) as usize;
        reader.read_exact(&mut buffer[..count])?;
        hash.update(&buffer[..count]);
        remaining -= count as u64;
    }
    Ok(())
}

impl Index {
    pub(super) fn parse(reader: &mut (impl Read + Seek)) -> Result<Self, ArchiveError> {
        let length = reader.seek(io::SeekFrom::End(0))?;
        if length < 24 {
            return Err(ArchiveError::InvalidFormat);
        }
        reader.seek(io::SeekFrom::Start(0))?;
        let magic = bytes::<8>(reader)?;
        if (&magic != ARCHIVE_MAGIC_V1 && &magic != ARCHIVE_MAGIC_V2)
            || bytes::<4>(reader)? != [0; 4]
        {
            return Err(ArchiveError::InvalidFormat);
        }
        let table_end = length - 8;
        reader.seek(io::SeekFrom::Start(table_end))?;
        let table_start = u64::from_le_bytes(bytes(reader)?);
        if table_start < 12 || table_start > table_end.saturating_sub(4) {
            return Err(ArchiveError::InvalidFormat);
        }
        if table_end - table_start > MAX_ARCHIVE_INDEX_BYTES {
            return Err(ArchiveError::LimitExceeded("archive index"));
        }
        reader.seek(io::SeekFrom::Start(12))?;
        let metadata = if &magic == ARCHIVE_MAGIC_V2 {
            let size = u32::from_le_bytes(bytes(reader)?) as u64;
            if size > MAX_ARCHIVE_METADATA_BYTES {
                return Err(ArchiveError::LimitExceeded("archive metadata"));
            }
            if 16u64.checked_add(size).is_none_or(|end| end > table_start) {
                return Err(ArchiveError::InvalidFormat);
            }
            let mut data = vec![0; size as usize];
            reader.read_exact(&mut data)?;
            Some(serde_json::from_slice(&data).map_err(|_| ArchiveError::InvalidFormat)?)
        } else {
            None
        };
        let data_start = reader.stream_position()?;
        reader.seek(io::SeekFrom::Start(table_start))?;
        let count = u32::from_le_bytes(bytes(reader)?) as usize;
        if count > MAX_ARCHIVE_ENTRIES {
            return Err(ArchiveError::LimitExceeded("archive entries"));
        }
        if count as u64 > (table_end - table_start - 4) / 19 {
            return Err(ArchiveError::InvalidFormat);
        }
        let mut entries = HashMap::new();
        entries
            .try_reserve(count)
            .map_err(|_| ArchiveError::LimitExceeded("archive index allocation"))?;
        let mut ranges = Vec::new();
        for _ in 0..count {
            let size = u16::from_le_bytes(bytes(reader)?) as usize;
            if size > MAX_ARCHIVE_PATH_BYTES {
                return Err(ArchiveError::LimitExceeded("archive path"));
            }
            if reader
                .stream_position()?
                .checked_add(size as u64 + 16)
                .is_none_or(|end| end > table_end)
            {
                return Err(ArchiveError::InvalidFormat);
            }
            let mut path = vec![0; size];
            reader.read_exact(&mut path)?;
            let path = String::from_utf8(path).map_err(|_| ArchiveError::InvalidFormat)?;
            if !valid_key(&path) || entries.contains_key(&path) {
                return Err(ArchiveError::InvalidFormat);
            }
            let offset = u64::from_le_bytes(bytes(reader)?);
            let size = u64::from_le_bytes(bytes(reader)?);
            let end = offset
                .checked_add(size)
                .ok_or(ArchiveError::InvalidFormat)?;
            if offset < data_start || end > table_start {
                return Err(ArchiveError::InvalidFormat);
            }
            if size > 0 {
                ranges.push((offset, end));
            }
            entries.insert(path.clone(), ArchiveEntry { path, offset, size });
        }
        if reader.stream_position()? != table_end {
            return Err(ArchiveError::InvalidFormat);
        }
        ranges.sort_unstable();
        if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(ArchiveError::InvalidFormat);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let digest = {
            let mut hash = Sha256::new();
            hash_region(reader, 0, data_start, &mut hash)?;
            hash_region(reader, table_start, length - table_start, &mut hash)?;
            hash.finalize().into()
        };
        Ok(Self {
            entries,
            metadata,
            length,
            data_start,
            table_start,
            #[cfg(not(target_arch = "wasm32"))]
            digest,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn matches_map(&self, bytes: &[u8]) -> bool {
        if bytes.len() as u64 != self.length {
            return false;
        }
        let (Ok(start), Ok(table)) = (
            usize::try_from(self.data_start),
            usize::try_from(self.table_start),
        ) else {
            return false;
        };
        let mut hash = Sha256::new();
        hash.update(&bytes[..start]);
        hash.update(&bytes[table..]);
        let digest: [u8; 32] = hash.finalize().into();
        digest == self.digest
    }
}

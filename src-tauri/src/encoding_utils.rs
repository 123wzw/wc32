use std::fs;
use std::path::Path;
use anyhow::{Result, Context};
use encoding_rs::{UTF_8, GBK, GB18030};
use chardetng::EncodingDetector;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileEncoding {
    Utf8,
    Utf8Bom,
    Gbk,
    Gb18030,
    Unknown,
}

impl FileEncoding {
    pub fn to_label(&self) -> &'static str {
        match self {
            FileEncoding::Utf8 => "UTF-8",
            FileEncoding::Utf8Bom => "UTF-8-BOM",
            FileEncoding::Gbk => "GBK",
            FileEncoding::Gb18030 => "GB18030",
            FileEncoding::Unknown => "Unknown",
        }
    }
}

pub struct EncodedFile {
    pub content: String,
    pub encoding: FileEncoding,
    pub original_bytes: Vec<u8>,
}

pub fn detect_encoding(bytes: &[u8]) -> FileEncoding {
    if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        return FileEncoding::Utf8Bom;
    }

    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        return FileEncoding::Unknown;
    }
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        return FileEncoding::Unknown;
    }

    let mut detector = EncodingDetector::new();
    detector.feed(bytes, true);
    let (encoding, _) = detector.guess_assess(None, true);

    match encoding.name() {
        "UTF-8" => FileEncoding::Utf8,
        "GBK" => FileEncoding::Gbk,
        "gb18030" => FileEncoding::Gb18030,
        "GB18030" => FileEncoding::Gb18030,
        _ => {
            if let Ok(s) = std::str::from_utf8(bytes) {
                let _ = s;
                FileEncoding::Utf8
            } else {
                FileEncoding::Gbk
            }
        }
    }
}

pub fn decode_bytes(bytes: &[u8], encoding: &FileEncoding) -> Result<String> {
    let content = match encoding {
        FileEncoding::Utf8 => {
            String::from_utf8(bytes.to_vec())
                .unwrap_or_else(|_| {
                    let (cow, _, _) = GB18030.decode(bytes);
                    cow.into_owned()
                })
        }
        FileEncoding::Utf8Bom => {
            let without_bom = if bytes.len() >= 3 { &bytes[3..] } else { &[] };
            String::from_utf8(without_bom.to_vec())
                .unwrap_or_else(|_| {
                    let (cow, _, _) = GB18030.decode(without_bom);
                    cow.into_owned()
                })
        }
        FileEncoding::Gbk => {
            let (cow, _, _) = GBK.decode(bytes);
            cow.into_owned()
        }
        FileEncoding::Gb18030 => {
            let (cow, _, _) = GB18030.decode(bytes);
            cow.into_owned()
        }
        FileEncoding::Unknown => {
            if let Ok(s) = String::from_utf8(bytes.to_vec()) {
                s
            } else {
                let (cow, _, _) = GB18030.decode(bytes);
                cow.into_owned()
            }
        }
    };

    Ok(content)
}

pub fn encode_content(content: &str, target_encoding: &FileEncoding) -> Result<Vec<u8>> {
    let bytes = match target_encoding {
        FileEncoding::Utf8 => {
            content.as_bytes().to_vec()
        }
        FileEncoding::Utf8Bom => {
            let mut result = vec![0xEF, 0xBB, 0xBF];
            result.extend_from_slice(content.as_bytes());
            result
        }
        FileEncoding::Gbk => {
            let (cow, _, _) = GBK.encode(content);
            cow.into_owned()
        }
        FileEncoding::Gb18030 => {
            let (cow, _, _) = GB18030.encode(content);
            cow.into_owned()
        }
        FileEncoding::Unknown => {
            content.as_bytes().to_vec()
        }
    };

    Ok(bytes)
}

pub fn read_file_with_encoding(path: &Path) -> Result<EncodedFile> {
    let bytes = fs::read(path)
        .with_context(|| format!("Failed to read file: {:?}", path))?;
    
    let encoding = detect_encoding(&bytes);
    let content = decode_bytes(&bytes, &encoding)?;

    Ok(EncodedFile {
        content,
        encoding,
        original_bytes: bytes,
    })
}

pub fn write_file_with_encoding(
    path: &Path,
    content: &str,
    original_encoding: &FileEncoding,
) -> Result<()> {
    let bytes = encode_content(content, original_encoding)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create parent dir: {:?}", parent))?;
    }

    fs::write(path, bytes)
        .with_context(|| format!("Failed to write file: {:?}", path))?;

    Ok(())
}

pub struct FileEncodingCache {
    cache: std::collections::HashMap<String, FileEncoding>,
}

impl FileEncodingCache {
    pub fn new() -> Self {
        Self {
            cache: std::collections::HashMap::new(),
        }
    }

    pub fn get(&self, path: &str) -> Option<&FileEncoding> {
        self.cache.get(path)
    }

    pub fn set(&mut self, path: String, encoding: FileEncoding) {
        self.cache.insert(path, encoding);
    }

    pub fn remove(&mut self, path: &str) {
        self.cache.remove(path);
    }
}

impl Default for FileEncodingCache {
    fn default() -> Self {
        Self::new()
    }
}

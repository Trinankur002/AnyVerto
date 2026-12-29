use anyvert_core::{AnyvertError, AtomicStage, Result, to_extended_length_path};
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Concatenates plain text files with a newline separator into `destination` atomically.
pub fn merge_text_files(
    sources: &[PathBuf],
    destination: &Path,
    allow_overwrite: bool,
) -> Result<u64> {
    if sources.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "sources".to_string(),
            reason: "at least one text file is required".to_string(),
        });
    }

    let stage = AtomicStage::create(destination)?;
    {
        let out =
            fs::File::create(stage.temp_path()).map_err(|e| AnyvertError::io(destination, e))?;
        let mut w = BufWriter::new(out);
        for (i, src) in sources.iter().enumerate() {
            if i > 0 {
                w.write_all(b"\n")
                    .map_err(|e| AnyvertError::io(destination, e))?;
            }
            let f = fs::File::open(to_extended_length_path(src))
                .map_err(|e| AnyvertError::io(src, e))?;
            let mut r = BufReader::new(f);
            std::io::copy(&mut r, &mut w).map_err(|e| AnyvertError::io(src, e))?;
        }
        w.flush().map_err(|e| AnyvertError::io(destination, e))?;
    }
    stage.commit(allow_overwrite)
}

/// Merges CSV files into `destination`, keeping the first file's header row and optionally
/// skipping matching header rows in subsequent files.
pub fn merge_csv_files(
    sources: &[PathBuf],
    destination: &Path,
    dedup_header: bool,
    allow_overwrite: bool,
) -> Result<u64> {
    if sources.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "sources".to_string(),
            reason: "at least one CSV file is required".to_string(),
        });
    }

    let stage = AtomicStage::create(destination)?;
    {
        let out =
            fs::File::create(stage.temp_path()).map_err(|e| AnyvertError::io(destination, e))?;
        let mut w = BufWriter::new(out);
        let mut expected_header: Option<String> = None;

        for (file_idx, src) in sources.iter().enumerate() {
            let f = fs::File::open(to_extended_length_path(src))
                .map_err(|e| AnyvertError::io(src, e))?;
            let reader = BufReader::new(f);
            for (line_idx, line_res) in reader.lines().enumerate() {
                let line = line_res.map_err(|e| AnyvertError::io(src, e))?;
                if file_idx == 0 && line_idx == 0 {
                    expected_header = Some(line.clone());
                } else if dedup_header
                    && line_idx == 0
                    && expected_header.as_deref() == Some(line.as_str())
                {
                    continue;
                }
                writeln!(w, "{line}").map_err(|e| AnyvertError::io(destination, e))?;
            }
        }
        w.flush().map_err(|e| AnyvertError::io(destination, e))?;
    }
    stage.commit(allow_overwrite)
}

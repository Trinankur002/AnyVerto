use anyvert_core::{
    AnyvertError, AtomicStage, DEFAULT_MAX_MEMORY_FILE_BYTES, Result, read_file_bounded,
    sanitize_filename_stem, to_extended_length_path,
};
use lopdf::{Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn load_pdf_bounded(path: &Path, context: &str) -> Result<Document> {
    let bytes = read_file_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, context)?;
    Document::load_mem(&bytes).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("failed to read PDF: {e}"),
    })
}

fn ensure_unencrypted(doc: &Document, path: &Path, op: &str) -> Result<()> {
    if doc.is_encrypted() {
        return Err(AnyvertError::InvalidOption {
            name: "pdf".to_string(),
            reason: format!(
                "cannot {op} encrypted PDF '{}' without decryption password",
                path.display()
            ),
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfInfo {
    pub page_count: usize,
    pub is_encrypted: bool,
    pub version: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
}

pub fn inspect_pdf(path: &Path) -> Result<PdfInfo> {
    let doc = load_pdf_bounded(path, "PDF inspect")?;
    let info_val = |key: &[u8]| -> Option<String> {
        let info_id = doc.trailer.get(b"Info").ok()?.as_reference().ok()?;
        let dict = doc.get_object(info_id).ok()?.as_dict().ok()?;
        let obj = dict.get(key).ok()?;
        match obj {
            Object::String(bytes, _) => Some(String::from_utf8_lossy(bytes).into_owned()),
            _ => None,
        }
    };
    let version = doc.version.clone();
    Ok(PdfInfo {
        page_count: doc.get_pages().len(),
        is_encrypted: doc.is_encrypted(),
        version,
        title: info_val(b"Title"),
        author: info_val(b"Author"),
        subject: info_val(b"Subject"),
        creator: info_val(b"Creator"),
    })
}

/// Rotates all pages of a PDF clockwise by `degrees` (must be a multiple of 90).
pub fn rotate_pdf_pages(
    source: &Path,
    destination: &Path,
    degrees: i64,
    allow_overwrite: bool,
) -> Result<u64> {
    let step = degrees.rem_euclid(360);
    if step % 90 != 0 {
        return Err(AnyvertError::InvalidOption {
            name: "degrees".to_string(),
            reason: format!("rotation must be a multiple of 90 (got {degrees})"),
        });
    }
    let mut doc = load_pdf_bounded(source, "PDF rotate")?;
    ensure_unencrypted(&doc, source, "rotate")?;
    let page_ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    for id in page_ids {
        if let Ok(Object::Dictionary(dict)) = doc.get_object_mut(id) {
            let current = dict
                .get(b"Rotate")
                .ok()
                .and_then(|o| o.as_i64().ok())
                .unwrap_or(0);
            dict.set("Rotate", (current + step).rem_euclid(360));
        }
    }
    let stage = AtomicStage::create(destination)?;
    doc.save(stage.temp_path())
        .map_err(|e| AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: format!("failed to save rotated PDF: {e}"),
        })?;
    stage.commit(allow_overwrite)
}

/// Best-effort plain text extraction from a PDF via `lopdf`.
pub fn extract_pdf_text(source: &Path) -> Result<String> {
    let doc = load_pdf_bounded(source, "PDF text extract")?;
    ensure_unencrypted(&doc, source, "extract text from")?;
    let page_nums: Vec<u32> = doc.get_pages().keys().copied().collect();
    doc.extract_text(&page_nums)
        .map_err(|e| AnyvertError::ImageError {
            path: source.to_path_buf(),
            message: format!("failed to extract PDF text: {e}"),
        })
}

/// Merges multiple PDFs into a single PDF atomically using pure-Rust `lopdf`.
pub fn merge_pdfs(sources: &[PathBuf], destination: &Path, allow_overwrite: bool) -> Result<u64> {
    if sources.len() < 2 {
        return Err(AnyvertError::InvalidOption {
            name: "sources".to_string(),
            reason: "at least 2 PDF files are required to merge".to_string(),
        });
    }

    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut document = Document::with_version("1.5");

    for src in sources {
        let mut doc = load_pdf_bounded(src, "PDF merge")?;
        ensure_unencrypted(&doc, src, "merge")?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, object_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(object_id) {
                documents_pages.insert(object_id, obj.clone());
            }
        }
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((object_id, object));
                }
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object
                        && let Ok(old_dict) = existing.as_dict()
                    {
                        dictionary.extend(old_dict);
                    }
                    pages_object = Some((
                        pages_object
                            .as_ref()
                            .map(|(id, _)| *id)
                            .unwrap_or(object_id),
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                document.objects.insert(object_id, object);
            }
        }
    }

    let Some((pages_id, pages_obj)) = pages_object else {
        return Err(AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: "merged PDF has no Pages root".to_string(),
        });
    };
    let Some((catalog_id, catalog_obj)) = catalog_object else {
        return Err(AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: "merged PDF has no Catalog root".to_string(),
        });
    };

    for (page_id, mut page_obj) in documents_pages.clone() {
        if let Ok(dict) = page_obj.as_dict_mut() {
            dict.set("Parent", pages_id);
        }
        document.objects.insert(page_id, page_obj);
    }

    if let Ok(mut pages_dict) = pages_obj.as_dict().cloned() {
        pages_dict.set("Count", documents_pages.len() as u32);
        pages_dict.set(
            "Kids",
            documents_pages
                .keys()
                .map(|&id| Object::Reference(id))
                .collect::<Vec<_>>(),
        );
        document
            .objects
            .insert(pages_id, Object::Dictionary(pages_dict));
    }

    if let Ok(mut cat_dict) = catalog_obj.as_dict().cloned() {
        cat_dict.set("Pages", pages_id);
        cat_dict.remove(b"Outlines");
        document
            .objects
            .insert(catalog_id, Object::Dictionary(cat_dict));
    }

    document.trailer.set("Root", catalog_id);
    document.max_id = document.objects.len() as u32;
    document.renumber_objects();
    document.compress();

    let stage = AtomicStage::create(destination)?;
    document
        .save(stage.temp_path())
        .map_err(|e| AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: format!("failed to save merged PDF: {e}"),
        })?;
    stage.commit(allow_overwrite)
}

/// Splits a PDF into one single-page PDF per page inside `out_dir`.
pub fn split_pdf_pages(source: &Path, out_dir: &Path) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let base_doc = load_pdf_bounded(source, "PDF split")?;
    ensure_unencrypted(&base_doc, source, "split")?;
    let pages = base_doc.get_pages();
    let total = pages.len();
    let stem = sanitize_filename_stem(
        &source
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "page".to_string()),
    );

    let mut outputs = Vec::with_capacity(total);
    for page_num in 1..=total as u32 {
        let mut single = base_doc.clone();
        let to_delete: Vec<u32> = (1..=total as u32).filter(|&p| p != page_num).collect();
        single.delete_pages(&to_delete);
        single.prune_objects();
        let dest = out_dir.join(format!("{stem}_page_{page_num:03}.pdf"));
        let stage = AtomicStage::create(&dest)?;
        single
            .save(stage.temp_path())
            .map_err(|e| AnyvertError::ImageError {
                path: dest.clone(),
                message: e.to_string(),
            })?;
        stage.commit(false)?;
        outputs.push(dest);
    }
    Ok(outputs)
}

/// Strips `/Info` and XMP `/Metadata` entries from a PDF for privacy.
pub fn strip_pdf_metadata(source: &Path, destination: &Path, allow_overwrite: bool) -> Result<u64> {
    let mut doc = load_pdf_bounded(source, "PDF metadata strip")?;
    ensure_unencrypted(&doc, source, "strip metadata from")?;
    doc.trailer.remove(b"Info");
    if let Ok(catalog) = doc.catalog_mut() {
        catalog.remove(b"Metadata");
    }
    doc.prune_objects();
    let stage = AtomicStage::create(destination)?;
    doc.save(stage.temp_path())
        .map_err(|e| AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: e.to_string(),
        })?;
    stage.commit(allow_overwrite)
}

/// Extracts raw embedded JPEG XObject images from a PDF document.
pub fn extract_pdf_images(source: &Path, out_dir: &Path) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let doc = load_pdf_bounded(source, "PDF image extract")?;
    ensure_unencrypted(&doc, source, "extract images from")?;
    let stem = sanitize_filename_stem(
        &source
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "pdf".to_string()),
    );

    let mut extracted = Vec::new();
    let mut idx = 1usize;
    for object in doc.objects.values() {
        if let Ok(stream) = object.as_stream() {
            let is_image = stream
                .dict
                .get(b"Subtype")
                .and_then(Object::as_name)
                .is_ok_and(|n| n == b"Image");
            let is_jpeg = stream
                .dict
                .get(b"Filter")
                .and_then(Object::as_name)
                .is_ok_and(|n| n == b"DCTDecode");
            if is_image && is_jpeg {
                let mut dest = out_dir.join(format!("{stem}_img_{idx:03}.jpg"));
                let mut suffix = 1u32;
                while to_extended_length_path(&dest).exists() && suffix <= 10_000 {
                    dest = out_dir.join(format!("{stem}_img_{idx:03} ({suffix}).jpg"));
                    suffix += 1;
                }
                let stage = AtomicStage::create(&dest)?;
                fs::write(stage.temp_path(), &stream.content)
                    .map_err(|e| AnyvertError::io(&dest, e))?;
                stage.commit(false)?;
                extracted.push(dest);
                idx += 1;
            }
        }
    }
    Ok(extracted)
}

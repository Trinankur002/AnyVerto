use anyvert_core::{
    AnyvertError, ConversionJob, ConversionWarning, EngineCapability, EngineDescriptor, FileEntry,
    FileFormat, Operation, Result,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

/// Trait implemented by every conversion / transformation engine in Anyvert.
pub trait ConversionEngine: Send + Sync {
    fn descriptor(&self) -> EngineDescriptor;

    /// Returns any non-fatal warnings before executing a conversion (e.g. alpha channel drop).
    fn preflight_warnings(&self, _job: &ConversionJob) -> Vec<ConversionWarning> {
        Vec::new()
    }

    /// Executes a single conversion job into `staging_path`.
    /// The caller owns atomic staging and cleanup on error or cancellation.
    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>>;
}

/// Describes how many selected files are compatible with a candidate global output format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalFormatOption {
    pub format: FileFormat,
    pub compatible_count: usize,
    pub total_selected: usize,
    pub compatible_ids: Vec<u64>,
    pub incompatible_ids: Vec<u64>,
}

/// Capability-based engine registry. The UI and CLI derive all valid targets dynamically here.
#[derive(Default)]
pub struct EngineRegistry {
    engines: Vec<Arc<dyn ConversionEngine>>,
}

impl EngineRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, engine: Arc<dyn ConversionEngine>) {
        self.engines.push(engine);
    }

    pub fn descriptors(&self) -> Vec<EngineDescriptor> {
        self.engines.iter().map(|e| e.descriptor()).collect()
    }

    /// Returns all sorted output formats supported for `input_format` under `operation`.
    pub fn compatible_outputs(
        &self,
        input_format: FileFormat,
        operation: Operation,
    ) -> Vec<FileFormat> {
        let mut outputs = BTreeSet::new();
        for engine in &self.engines {
            let desc = engine.descriptor();
            if !desc.available {
                continue;
            }
            for cap in &desc.capabilities {
                if cap.operation == operation && cap.input_formats.contains(&input_format) {
                    for &out in &cap.output_formats {
                        outputs.insert(out);
                    }
                }
            }
        }
        outputs.into_iter().collect()
    }

    /// Computes global output format compatibility across all checked files in the workspace.
    /// Every option reports the exact count of compatible vs incompatible selected items.
    pub fn global_format_options(
        &self,
        entries: &[FileEntry],
        operation: Operation,
    ) -> Vec<GlobalFormatOption> {
        let selected: Vec<&FileEntry> = entries.iter().filter(|e| e.selected).collect();
        if selected.is_empty() {
            return Vec::new();
        }

        let mut all_targets = BTreeSet::new();
        let per_entry: Vec<(u64, Vec<FileFormat>)> = selected
            .iter()
            .map(|e| {
                let outs = self.compatible_outputs(e.detected_format, operation);
                for &fmt in &outs {
                    all_targets.insert(fmt);
                }
                (e.id, outs)
            })
            .collect();

        all_targets
            .into_iter()
            .map(|format| {
                let mut compatible_ids = Vec::new();
                let mut incompatible_ids = Vec::new();
                for (id, outs) in &per_entry {
                    if outs.contains(&format) {
                        compatible_ids.push(*id);
                    } else {
                        incompatible_ids.push(*id);
                    }
                }
                GlobalFormatOption {
                    format,
                    compatible_count: compatible_ids.len(),
                    total_selected: selected.len(),
                    compatible_ids,
                    incompatible_ids,
                }
            })
            .collect()
    }

    /// Finds an available engine capable of executing `(operation, input -> output)`.
    pub fn resolve_engine(
        &self,
        operation: Operation,
        input: FileFormat,
        output: FileFormat,
    ) -> Result<(Arc<dyn ConversionEngine>, EngineCapability)> {
        for engine in &self.engines {
            let desc = engine.descriptor();
            if !desc.available {
                continue;
            }
            if let Some(cap) = desc.capabilities.into_iter().find(|cap| {
                cap.operation == operation
                    && cap.input_formats.contains(&input)
                    && cap.output_formats.contains(&output)
            }) {
                return Ok((Arc::clone(engine), cap));
            }
        }
        Err(AnyvertError::UnsupportedConversion {
            from: input.display_name().to_string(),
            to: output.display_name().to_string(),
            reason: format!(
                "no available engine supports {} for {} -> {}",
                operation.display_name(),
                input.display_name(),
                output.display_name()
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyvert_core::{CapabilityArity, JobStatus};
    use std::path::PathBuf;

    struct DummyImageEngine;

    impl ConversionEngine for DummyImageEngine {
        fn descriptor(&self) -> EngineDescriptor {
            EngineDescriptor {
                id: "dummy-img".to_string(),
                name: "Dummy Image".to_string(),
                version: "0.1.0".to_string(),
                license: "MIT".to_string(),
                external_dependencies: vec![],
                supports_batch: true,
                supports_merge: false,
                supports_split: false,
                available: true,
                capabilities: vec![EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Png, FileFormat::Jpeg],
                    output_formats: vec![FileFormat::Png, FileFormat::Jpeg, FileFormat::WebP],
                    arity: CapabilityArity::Batch,
                    supports_resize: true,
                    supports_quality: true,
                    limitations: vec![],
                }],
                limitations: vec![],
            }
        }

        fn execute_to_stage(
            &self,
            _job: &ConversionJob,
            _staging_path: &Path,
        ) -> Result<Vec<ConversionWarning>> {
            Ok(vec![])
        }
    }

    fn make_entry(id: u64, fmt: FileFormat, selected: bool) -> FileEntry {
        FileEntry {
            id,
            path: PathBuf::from(format!("file_{id}.{}", fmt.extension())),
            filename: format!("file_{id}.{}", fmt.extension()),
            extension: fmt.extension().to_string(),
            size_bytes: 100,
            modified_unix_secs: None,
            modified_display: String::new(),
            detected_format: fmt,
            extension_format: fmt,
            mime_type: None,
            extension_matches: true,
            selected,
            target_format: None,
            status: JobStatus::Ready,
            warnings: vec![],
            output_path: None,
            output_size_bytes: None,
            error_message: None,
        }
    }

    #[test]
    fn computes_global_compatibility_counts_accurately() {
        let mut reg = EngineRegistry::new();
        reg.register(Arc::new(DummyImageEngine));

        let entries = vec![
            make_entry(1, FileFormat::Png, true),
            make_entry(2, FileFormat::Pdf, true),
            make_entry(3, FileFormat::Jpeg, false), // unselected
        ];
        let opts = reg.global_format_options(&entries, Operation::Convert);
        let webp = opts.iter().find(|o| o.format == FileFormat::WebP).unwrap();
        assert_eq!(webp.compatible_count, 1);
        assert_eq!(webp.total_selected, 2);
        assert_eq!(webp.compatible_ids, vec![1]);
        assert_eq!(webp.incompatible_ids, vec![2]);
    }
}

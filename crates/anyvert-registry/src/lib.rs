use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionFidelity, ConversionJob, ConversionWarning,
    EngineCapability, EngineDescriptor, FileEntry, FileFormat, FormatCapabilities, Operation,
    OperationSemantic, Result,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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

    /// Cooperative-cancellation-aware variant called by batch execution. Engines with
    /// long loops override this to check `cancel` mid-operation and clean up promptly.
    fn execute_to_stage_cancellable(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
        cancel: &AtomicBool,
    ) -> Result<Vec<ConversionWarning>> {
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        self.execute_to_stage(job, staging_path)
    }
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

/// Directed conversion edge exposed by the capability registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversionEdge {
    pub engine_id: String,
    pub operation: Operation,
    pub source: FileFormat,
    pub target: FileFormat,
    pub semantic: OperationSemantic,
    pub fidelity: ConversionFidelity,
    pub arity: CapabilityArity,
    pub supports_resize: bool,
    pub supports_quality: bool,
    pub notes: Option<String>,
}

/// Owned, fully serializable snapshot of `FormatCapabilities`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatCapabilitiesOwned {
    pub can_read: bool,
    pub can_write: bool,
    pub can_inspect: bool,
    pub can_preview: bool,
    pub can_batch: bool,
    pub preserves_metadata: bool,
    pub preserves_animation: bool,
    pub preserves_transparency: bool,
    pub multipage_or_multitrack: bool,
    pub domain: String,
    pub notes: String,
}

impl From<FormatCapabilities> for FormatCapabilitiesOwned {
    fn from(c: FormatCapabilities) -> Self {
        Self {
            can_read: c.can_read,
            can_write: c.can_write,
            can_inspect: c.can_inspect,
            can_preview: c.can_preview,
            can_batch: c.can_batch,
            preserves_metadata: c.preserves_metadata,
            preserves_animation: c.preserves_animation,
            preserves_transparency: c.preserves_transparency,
            multipage_or_multitrack: c.multipage_or_multitrack,
            domain: c.domain.to_string(),
            notes: c.notes.to_string(),
        }
    }
}

/// Entry in the machine-readable format catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatCatalogEntry {
    pub id: String,
    pub display_name: String,
    pub extension: String,
    pub mime_type: Option<String>,
    pub category: String,
    pub domain: String,
    pub capabilities: FormatCapabilitiesOwned,
    pub active_convert_outputs: Vec<String>,
}

/// Machine-readable conversion compatibility matrix generated from the live registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityMatrix {
    pub total_formats: usize,
    pub active_input_formats: usize,
    pub active_output_formats: usize,
    pub total_convert_edges: usize,
    pub engines: Vec<String>,
    pub formats: Vec<FormatCatalogEntry>,
    pub edges: Vec<ConversionEdge>,
}

impl CompatibilityMatrix {
    /// Renders a clean Markdown compatibility report strictly from verified registry data.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# AnyVerto Format Compatibility Matrix\n\n");
        out.push_str(
            "> Generated directly from `EngineRegistry` via `anyverto-cli matrix --markdown`.\n",
        );
        out.push_str("> Every conversion edge listed here corresponds to a compiled, self-contained native engine path.\n\n");
        out.push_str("## Summary\n\n");
        out.push_str(&format!(
            "- **Registered formats:** {}\n",
            self.total_formats
        ));
        out.push_str(&format!(
            "- **Active `Convert` input formats:** {}\n",
            self.active_input_formats
        ));
        out.push_str(&format!(
            "- **Active `Convert` output formats:** {}\n",
            self.active_output_formats
        ));
        out.push_str(&format!(
            "- **Directed `Convert` edges:** {}\n",
            self.total_convert_edges
        ));
        out.push_str(&format!(
            "- **Built-in engines ({}):** {}\n\n",
            self.engines.len(),
            self.engines.join(", ")
        ));

        out.push_str("## Format Catalog\n\n");
        out.push_str(
            "| Format | Ext | Domain | Read | Write | Inspect | Alpha | Anim | Outputs |\n",
        );
        out.push_str("| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :--- |\n");
        for f in &self.formats {
            let yn = |b: bool| if b { "Yes" } else { "No" };
            let outs = if f.active_convert_outputs.is_empty() {
                "—".to_string()
            } else {
                f.active_convert_outputs.join(", ")
            };
            out.push_str(&format!(
                "| **{}** | `.{}` | {} | {} | {} | {} | {} | {} | {} |\n",
                f.display_name,
                f.extension,
                f.domain,
                yn(f.capabilities.can_read),
                yn(f.capabilities.can_write),
                yn(f.capabilities.can_inspect),
                yn(f.capabilities.preserves_transparency),
                yn(f.capabilities.preserves_animation),
                outs
            ));
        }

        out.push_str("\n## Conversion Graph by Engine & Semantic\n\n");
        let mut by_engine: BTreeMap<&str, Vec<&ConversionEdge>> = BTreeMap::new();
        for edge in &self.edges {
            by_engine
                .entry(edge.engine_id.as_str())
                .or_default()
                .push(edge);
        }

        for (engine_id, edges) in by_engine {
            out.push_str(&format!("### `{engine_id}` ({} edges)\n\n", edges.len()));
            out.push_str("| Source | Target | Operation | Semantic | Fidelity | Notes |\n");
            out.push_str("| :--- | :--- | :--- | :--- | :--- | :--- |\n");
            for e in edges {
                out.push_str(&format!(
                    "| {} | {} | {} | {} | {} | {} |\n",
                    e.source.display_name(),
                    e.target.display_name(),
                    e.operation.display_name(),
                    e.semantic.display_name(),
                    e.fidelity.display_name(),
                    e.notes.as_deref().unwrap_or("—")
                ));
            }
            out.push('\n');
        }

        out
    }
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

    /// Lists every real directed edge advertised by available engines.
    /// Uses `cap.edges` strictly when provided; otherwise expands `input_formats × output_formats`.
    pub fn conversion_edges(&self, operation_filter: Option<Operation>) -> Vec<ConversionEdge> {
        let mut out = Vec::new();
        for engine in &self.engines {
            let desc = engine.descriptor();
            if !desc.available {
                continue;
            }
            for cap in &desc.capabilities {
                if let Some(op) = operation_filter
                    && cap.operation != op
                {
                    continue;
                }
                if !cap.edges.is_empty() {
                    for edge in &cap.edges {
                        out.push(ConversionEdge {
                            engine_id: desc.id.clone(),
                            operation: cap.operation,
                            source: edge.source,
                            target: edge.target,
                            semantic: edge.semantic,
                            fidelity: edge.fidelity,
                            arity: cap.arity,
                            supports_resize: cap.supports_resize,
                            supports_quality: cap.supports_quality,
                            notes: edge.notes.clone(),
                        });
                    }
                } else {
                    for &src in &cap.input_formats {
                        for &dst in &cap.output_formats {
                            out.push(ConversionEdge {
                                engine_id: desc.id.clone(),
                                operation: cap.operation,
                                source: src,
                                target: dst,
                                semantic: default_semantic(cap.operation),
                                fidelity: ConversionFidelity::WithLimitations,
                                arity: cap.arity,
                                supports_resize: cap.supports_resize,
                                supports_quality: cap.supports_quality,
                                notes: None,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    /// Returns the directed edge metadata for a specific `(operation, input -> output)` pair.
    pub fn edge_info(
        &self,
        operation: Operation,
        input: FileFormat,
        output: FileFormat,
    ) -> Option<ConversionEdge> {
        self.conversion_edges(Some(operation))
            .into_iter()
            .find(|e| e.source == input && e.target == output)
    }

    /// Builds a machine-readable compatibility matrix from the live registry and format catalog.
    pub fn compatibility_matrix(&self) -> CompatibilityMatrix {
        let edges = self.conversion_edges(Some(Operation::Convert));
        let mut inputs = BTreeSet::new();
        let mut outputs = BTreeSet::new();
        let mut outputs_by_src: BTreeMap<FileFormat, BTreeSet<String>> = BTreeMap::new();
        for e in &edges {
            inputs.insert(e.source);
            outputs.insert(e.target);
            outputs_by_src
                .entry(e.source)
                .or_default()
                .insert(e.target.display_name().to_string());
        }

        let formats = FileFormat::ALL
            .iter()
            .map(|&fmt| FormatCatalogEntry {
                id: format!("{fmt:?}").to_ascii_lowercase(),
                display_name: fmt.display_name().to_string(),
                extension: fmt.extension().to_string(),
                mime_type: fmt.mime_type().map(str::to_string),
                category: fmt.category().display_name().to_string(),
                domain: fmt.domain_label().to_string(),
                capabilities: fmt.capabilities().into(),
                active_convert_outputs: outputs_by_src
                    .get(&fmt)
                    .map(|s| s.iter().cloned().collect())
                    .unwrap_or_default(),
            })
            .collect();

        let engines = self
            .descriptors()
            .into_iter()
            .filter(|d| d.available)
            .map(|d| d.id)
            .collect();

        CompatibilityMatrix {
            total_formats: FileFormat::ALL.len(),
            active_input_formats: inputs.len(),
            active_output_formats: outputs.len(),
            total_convert_edges: edges.len(),
            engines,
            formats,
            edges,
        }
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
                if cap.operation != operation {
                    continue;
                }
                if !cap.edges.is_empty() {
                    for edge in &cap.edges {
                        if edge.source == input_format {
                            outputs.insert(edge.target);
                        }
                    }
                } else if cap.input_formats.contains(&input_format) {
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
                if cap.operation != operation {
                    return false;
                }
                if !cap.edges.is_empty() {
                    cap.edges
                        .iter()
                        .any(|e| e.source == input && e.target == output)
                } else {
                    cap.input_formats.contains(&input) && cap.output_formats.contains(&output)
                }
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

fn default_semantic(op: Operation) -> OperationSemantic {
    match op {
        Operation::Convert => OperationSemantic::Convert,
        Operation::Compress => OperationSemantic::Compress,
        Operation::Resize => OperationSemantic::Rasterize,
        Operation::Extract => OperationSemantic::TextExtract,
        _ => OperationSemantic::Convert,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyvert_core::{ConversionEdgeDescriptor, JobStatus};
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
                    edges: vec![
                        ConversionEdgeDescriptor {
                            source: FileFormat::Png,
                            target: FileFormat::WebP,
                            semantic: OperationSemantic::Convert,
                            fidelity: ConversionFidelity::Lossless,
                            notes: None,
                        },
                        ConversionEdgeDescriptor {
                            source: FileFormat::Jpeg,
                            target: FileFormat::Png,
                            semantic: OperationSemantic::Convert,
                            fidelity: ConversionFidelity::Lossless,
                            notes: None,
                        },
                    ],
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
    fn computes_global_compatibility_counts_and_respects_explicit_edges() {
        let mut reg = EngineRegistry::new();
        reg.register(Arc::new(DummyImageEngine));

        // Explicit edges block phantom JPEG -> WebP pair even though both are in input/output vecs.
        assert_eq!(
            reg.compatible_outputs(FileFormat::Png, Operation::Convert),
            vec![FileFormat::WebP]
        );
        assert!(
            reg.resolve_engine(Operation::Convert, FileFormat::Jpeg, FileFormat::WebP)
                .is_err()
        );

        let entries = vec![
            make_entry(1, FileFormat::Png, true),
            make_entry(2, FileFormat::Pdf, true),
            make_entry(3, FileFormat::Jpeg, false),
        ];
        let opts = reg.global_format_options(&entries, Operation::Convert);
        let webp = opts.iter().find(|o| o.format == FileFormat::WebP).unwrap();
        assert_eq!(webp.compatible_count, 1);
        assert_eq!(webp.total_selected, 2);
        assert_eq!(webp.compatible_ids, vec![1]);
        assert_eq!(webp.incompatible_ids, vec![2]);

        let matrix = reg.compatibility_matrix();
        assert_eq!(matrix.total_convert_edges, 2);
        assert!(matrix.to_markdown().contains("dummy-img"));
    }
}

use anyvert_core::{
    AnyvertError, AppConfig, AtomicStage, CollisionPolicy, ConversionJob, ConversionOptions,
    ConversionResult, EngineDescriptor, FileEntry, FileFormat, JobStatus, Operation, OutputPolicy,
    ProgressEvent, Result, normalize_path_key, plan_output_path_set,
};
use anyvert_detect::inspect_file;
use anyvert_registry::{EngineRegistry, GlobalFormatOption};
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::{
    DataMarkupEngine, EbookDocumentEngine, FontConvertEngine, GisVectorEngine, Mesh3dEngine,
    NativeAudioEngine, NativeOfficeWriter, PureArchiveEngine, RasterImageEngine, VectorPdfEngine,
};

#[derive(Debug, Clone, Default)]
pub struct BatchSummary {
    pub results: Vec<ConversionResult>,
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cancelled: usize,
}

pub struct AnyvertService {
    registry: EngineRegistry,
    config: AppConfig,
    next_id: u64,
}

fn register_builtin_engines(registry: &mut EngineRegistry) {
    registry.register(Arc::new(RasterImageEngine::new()));
    registry.register(Arc::new(VectorPdfEngine::new()));
    registry.register(Arc::new(DataMarkupEngine::new()));
    registry.register(Arc::new(PureArchiveEngine::new()));
    registry.register(Arc::new(NativeAudioEngine::new()));
    registry.register(Arc::new(NativeOfficeWriter::new()));
    registry.register(Arc::new(EbookDocumentEngine::new()));
    registry.register(Arc::new(Mesh3dEngine::new()));
    registry.register(Arc::new(GisVectorEngine::new()));
    registry.register(Arc::new(FontConvertEngine::new()));
}

impl Default for AnyvertService {
    fn default() -> Self {
        Self::new()
    }
}

impl AnyvertService {
    pub fn new() -> Self {
        let mut registry = EngineRegistry::new();
        register_builtin_engines(&mut registry);
        Self {
            registry,
            config: AppConfig::default(),
            next_id: 1,
        }
    }

    pub fn registry(&self) -> &EngineRegistry {
        &self.registry
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn engine_descriptors(&self) -> Vec<EngineDescriptor> {
        self.registry.descriptors()
    }

    /// Rebuilds the built-in capability registry.
    pub fn refresh_engines(&mut self) {
        let mut registry = EngineRegistry::new();
        register_builtin_engines(&mut registry);
        self.registry = registry;
    }

    /// Inspects a file path via magic bytes and returns a populated `FileEntry` with a sensible
    /// default target format derived from the registry (never hardcoded).
    pub fn import_file(&mut self, path: &Path) -> Result<FileEntry> {
        let id = self.next_id;
        self.next_id += 1;
        let mut entry = inspect_file(id, path)?;
        let compatible = self
            .registry
            .compatible_outputs(entry.detected_format, Operation::Convert);
        entry.target_format = compatible
            .iter()
            .copied()
            .find(|&fmt| fmt != entry.detected_format)
            .or_else(|| compatible.first().copied());
        Ok(entry)
    }

    pub fn compatible_outputs(&self, format: FileFormat) -> Vec<FileFormat> {
        self.registry.compatible_outputs(format, Operation::Convert)
    }

    pub fn global_format_options(&self, entries: &[FileEntry]) -> Vec<GlobalFormatOption> {
        self.registry
            .global_format_options(entries, Operation::Convert)
    }

    /// Applies `target` strictly to compatible checked entries and returns `(applied, incompatible)`.
    pub fn apply_global_format(
        &self,
        entries: &mut [FileEntry],
        target: FileFormat,
    ) -> (usize, usize) {
        let mut applied = 0usize;
        let mut incompatible = 0usize;
        for entry in entries.iter_mut().filter(|e| e.selected) {
            let compatible = self
                .registry
                .compatible_outputs(entry.detected_format, Operation::Convert);
            if compatible.contains(&target) {
                entry.target_format = Some(target);
                applied += 1;
            } else {
                incompatible += 1;
            }
        }
        (applied, incompatible)
    }

    /// Executes a batch using a sequential path when `jobs.len() <= 1`.
    pub fn execute_batch<F>(
        &self,
        jobs: &[ConversionJob],
        cancel_flag: &AtomicBool,
        on_progress: F,
    ) -> BatchSummary
    where
        F: FnMut(ProgressEvent) + Send,
    {
        self.execute_batch_parallel(jobs, 1, cancel_flag, on_progress)
    }

    /// Executes a batch across up to `concurrency` worker threads with collision-safe path
    /// reservation, atomic temp-to-dest commits, cooperative cancellation, and live progress.
    pub fn execute_batch_parallel<F>(
        &self,
        jobs: &[ConversionJob],
        concurrency: usize,
        cancel_flag: &AtomicBool,
        on_progress: F,
    ) -> BatchSummary
    where
        F: FnMut(ProgressEvent) + Send,
    {
        let total = jobs.len();
        let workers = concurrency.clamp(1, 8).min(total.max(1));
        crate::logging::log_info(
            "batch",
            &format!("starting parallel batch: {total} job(s), {workers} worker(s)"),
        );
        let callback = Mutex::new(on_progress);
        callback
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .call_progress(ProgressEvent::BatchStarted { total });

        let next_idx = AtomicUsize::new(0);
        let reserved_keys: Mutex<HashSet<String>> = Mutex::new(HashSet::with_capacity(total));
        let results: Mutex<Vec<ConversionResult>> = Mutex::new(Vec::with_capacity(total));

        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let index = next_idx.fetch_add(1, Ordering::Relaxed);
                        if index >= total {
                            break;
                        }
                        let job = &jobs[index];

                        if cancel_flag.load(Ordering::Relaxed) {
                            let res = ConversionResult {
                                file_id: job.file_id,
                                source_path: job.source_path.clone(),
                                output_path: None,
                                status: JobStatus::Cancelled,
                                output_size_bytes: None,
                                warnings: Vec::new(),
                                error_message: Some("Cancelled before start.".to_string()),
                                renamed_from_collision: false,
                            };
                            results
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .push(res.clone());
                            callback
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .call_progress(ProgressEvent::JobFinished {
                                    index,
                                    total,
                                    result: res,
                                });
                            continue;
                        }

                        let filename = job
                            .source_path
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        callback
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .call_progress(ProgressEvent::JobStarted {
                                file_id: job.file_id,
                                index,
                                total,
                                filename,
                            });

                        let result = self.execute_single_job(job, cancel_flag, &reserved_keys);
                        results
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .push(result.clone());
                        callback
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .call_progress(ProgressEvent::JobFinished {
                                index,
                                total,
                                result,
                            });
                    }
                });
            }
        });

        let results = results.into_inner().unwrap_or_else(|e| e.into_inner());
        let mut summary = BatchSummary::default();
        for res in &results {
            match res.status {
                JobStatus::Succeeded => summary.succeeded += 1,
                JobStatus::Failed => summary.failed += 1,
                JobStatus::Skipped => summary.skipped += 1,
                JobStatus::Cancelled => summary.cancelled += 1,
                _ => {}
            }
        }
        summary.results = results;
        crate::logging::log_info(
            "batch",
            &format!(
                "finished batch: {} succeeded, {} failed, {} skipped, {} cancelled",
                summary.succeeded, summary.failed, summary.skipped, summary.cancelled
            ),
        );

        callback
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .call_progress(ProgressEvent::BatchFinished {
                succeeded: summary.succeeded,
                failed: summary.failed,
                skipped: summary.skipped,
                cancelled: summary.cancelled,
            });
        summary
    }

    fn execute_single_job(
        &self,
        job: &ConversionJob,
        cancel_flag: &AtomicBool,
        reserved_keys: &Mutex<HashSet<String>>,
    ) -> ConversionResult {
        let (engine, _cap) = match self.registry.resolve_engine(
            Operation::Convert,
            job.source_format,
            job.target_format,
        ) {
            Ok(pair) => pair,
            Err(err) => {
                crate::logging::log_error("job", &err.to_string());
                return ConversionResult {
                    file_id: job.file_id,
                    source_path: job.source_path.clone(),
                    output_path: None,
                    status: JobStatus::Failed,
                    output_size_bytes: None,
                    warnings: Vec::new(),
                    error_message: Some(err.to_string()),
                    renamed_from_collision: false,
                };
            }
        };

        // Atomically reserve the destination path across parallel worker threads in O(1).
        let mut effective_policy = job.output_policy.clone();
        effective_policy.collision = job.options.resolve_collision(job.output_policy.collision);
        let planned = {
            let mut guard = reserved_keys.lock().unwrap_or_else(|e| e.into_inner());
            match plan_output_path_set(
                &job.source_path,
                job.target_format,
                &effective_policy,
                &guard,
            ) {
                Ok(p) => {
                    if p.skipped_reason.is_none() {
                        guard.insert(normalize_path_key(&p.path));
                    }
                    p
                }
                Err(err) => {
                    crate::logging::log_error("job", &err.to_string());
                    return ConversionResult {
                        file_id: job.file_id,
                        source_path: job.source_path.clone(),
                        output_path: None,
                        status: JobStatus::Failed,
                        output_size_bytes: None,
                        warnings: Vec::new(),
                        error_message: Some(err.to_string()),
                        renamed_from_collision: false,
                    };
                }
            }
        };

        if let Some(reason) = planned.skipped_reason {
            return ConversionResult {
                file_id: job.file_id,
                source_path: job.source_path.clone(),
                output_path: Some(planned.path),
                status: JobStatus::Skipped,
                output_size_bytes: None,
                warnings: Vec::new(),
                error_message: Some(reason),
                renamed_from_collision: false,
            };
        }

        let stage = match AtomicStage::create(&planned.path) {
            Ok(s) => s,
            Err(err) => {
                crate::logging::log_error("job", &err.to_string());
                return ConversionResult {
                    file_id: job.file_id,
                    source_path: job.source_path.clone(),
                    output_path: Some(planned.path),
                    status: JobStatus::Failed,
                    output_size_bytes: None,
                    warnings: Vec::new(),
                    error_message: Some(err.to_string()),
                    renamed_from_collision: planned.renamed_from_collision,
                };
            }
        };

        let mut warnings =
            match engine.execute_to_stage_cancellable(job, stage.temp_path(), cancel_flag) {
                Ok(w) => w,
                Err(AnyvertError::Cancelled) => {
                    drop(stage);
                    return ConversionResult {
                        file_id: job.file_id,
                        source_path: job.source_path.clone(),
                        output_path: None,
                        status: JobStatus::Cancelled,
                        output_size_bytes: None,
                        warnings: Vec::new(),
                        error_message: Some("Cancelled during processing.".to_string()),
                        renamed_from_collision: planned.renamed_from_collision,
                    };
                }
                Err(err) => {
                    drop(stage);
                    crate::logging::log_error(
                        "job",
                        &format!(
                            "{} -> {}: {err}",
                            job.source_path.display(),
                            job.target_format
                        ),
                    );
                    return ConversionResult {
                        file_id: job.file_id,
                        source_path: job.source_path.clone(),
                        output_path: None,
                        status: JobStatus::Failed,
                        output_size_bytes: None,
                        warnings: Vec::new(),
                        error_message: Some(err.to_string()),
                        renamed_from_collision: planned.renamed_from_collision,
                    };
                }
            };

        // Apply per-file metadata stripping on the temp stage BEFORE atomic commit.
        if job.options.strip_metadata
            && matches!(
                job.target_format,
                FileFormat::Jpeg | FileFormat::Png | FileFormat::WebP | FileFormat::Tiff
            )
            && let Err(err) =
                crate::strip_image_metadata(stage.temp_path(), stage.temp_path(), true)
        {
            warnings.push(anyvert_core::ConversionWarning::warning(
                "METADATA_STRIP_FAILED",
                format!("Metadata stripping failed (output kept unmodified): {err}"),
            ));
        }

        if cancel_flag.load(Ordering::Relaxed) {
            drop(stage);
            return ConversionResult {
                file_id: job.file_id,
                source_path: job.source_path.clone(),
                output_path: None,
                status: JobStatus::Cancelled,
                output_size_bytes: None,
                warnings,
                error_message: Some("Cancelled before commit.".to_string()),
                renamed_from_collision: planned.renamed_from_collision,
            };
        }

        let allow_overwrite = effective_policy.collision == CollisionPolicy::Overwrite;
        match stage.commit(allow_overwrite) {
            Ok(size) => ConversionResult {
                file_id: job.file_id,
                source_path: job.source_path.clone(),
                output_path: Some(planned.path),
                status: JobStatus::Succeeded,
                output_size_bytes: Some(size),
                warnings,
                error_message: None,
                renamed_from_collision: planned.renamed_from_collision,
            },
            Err(err) => ConversionResult {
                file_id: job.file_id,
                source_path: job.source_path.clone(),
                output_path: None,
                status: JobStatus::Failed,
                output_size_bytes: None,
                warnings,
                error_message: Some(err.to_string()),
                renamed_from_collision: planned.renamed_from_collision,
            },
        }
    }

    pub fn build_job(
        entry: &FileEntry,
        target_format: FileFormat,
        options: ConversionOptions,
        output_policy: OutputPolicy,
    ) -> ConversionJob {
        ConversionJob {
            file_id: entry.id,
            source_path: entry.path.clone(),
            source_format: entry.detected_format,
            target_format,
            options,
            output_policy,
        }
    }
}

trait ProgressFn {
    fn call_progress(&mut self, event: ProgressEvent);
}

impl<F: FnMut(ProgressEvent)> ProgressFn for F {
    fn call_progress(&mut self, event: ProgressEvent) {
        self(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{combine_images_to_pdf, merge_csv_files, merge_text_files};
    use image::{Rgba, RgbaImage};
    use std::fs;

    fn write_sample_png(path: &Path, transparent: bool) {
        let img = RgbaImage::from_fn(24, 16, |x, y| {
            if transparent && x < 8 {
                Rgba([255, 0, 0, 0])
            } else {
                Rgba([(x * 10) as u8, (y * 15) as u8, 180, 255])
            }
        });
        img.save_with_format(path, image::ImageFormat::Png).unwrap();
    }

    #[test]
    fn converts_png_to_jpeg_with_alpha_warning_and_no_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("transparent.png");
        let out_dir = dir.path().join("out");
        write_sample_png(&src, true);

        let mut svc = AnyvertService::new();
        let entry = svc.import_file(&src).unwrap();
        assert_eq!(entry.detected_format, FileFormat::Png);

        let job = AnyvertService::build_job(
            &entry,
            FileFormat::Jpeg,
            ConversionOptions {
                quality: Some(80),
                width: Some(12),
                height: None,
                preserve_aspect: true,
                ..Default::default()
            },
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        );

        let cancel = AtomicBool::new(false);
        let summary = svc.execute_batch(std::slice::from_ref(&job), &cancel, |_| {});
        assert_eq!(summary.succeeded, 1);
        assert_eq!(summary.failed, 0);

        let res = &summary.results[0];
        let out_path = res.output_path.as_ref().unwrap();
        assert_eq!(out_path, &out_dir.join("transparent.jpg"));
        assert!(res.warnings.iter().any(|w| w.code == "alpha_flattened"));

        let decoded = image::open(out_path).unwrap();
        assert_eq!(decoded.width(), 12);
        assert_eq!(decoded.height(), 8);

        let summary2 = svc.execute_batch(&[job], &cancel, |_| {});
        assert_eq!(summary2.succeeded, 1);
        assert!(summary2.results[0].renamed_from_collision);
        assert_eq!(
            summary2.results[0].output_path.as_ref().unwrap(),
            &out_dir.join("transparent (1).jpg")
        );
    }

    #[test]
    fn converts_extended_image_formats_including_ico_and_bmp() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("icon.png");
        write_sample_png(&src, true);

        let mut svc = AnyvertService::new();
        let entry = svc.import_file(&src).unwrap();
        let cancel = AtomicBool::new(false);

        for target in [
            FileFormat::WebP,
            FileFormat::Gif,
            FileFormat::Bmp,
            FileFormat::Tiff,
            FileFormat::Ico,
        ] {
            let s = svc.execute_batch(
                &[AnyvertService::build_job(
                    &entry,
                    target,
                    ConversionOptions::default(),
                    OutputPolicy::default(),
                )],
                &cancel,
                |_| {},
            );
            assert_eq!(s.succeeded, 1, "failed for {target}");
            assert!(s.results[0].output_path.as_ref().unwrap().exists());
        }
    }

    #[test]
    fn parallel_batch_avoids_filename_collisions_across_threads() {
        let dir = tempfile::tempdir().unwrap();
        let src1 = dir.path().join("a").join("same.png");
        let src2 = dir.path().join("b").join("same.png");
        let out_dir = dir.path().join("merged_out");
        fs::create_dir_all(src1.parent().unwrap()).unwrap();
        fs::create_dir_all(src2.parent().unwrap()).unwrap();
        write_sample_png(&src1, false);
        write_sample_png(&src2, false);

        let mut svc = AnyvertService::new();
        let e1 = svc.import_file(&src1).unwrap();
        let e2 = svc.import_file(&src2).unwrap();
        let policy = OutputPolicy {
            output_dir: Some(out_dir.clone()),
            collision: CollisionPolicy::AutoRename,
            protect_source: true,
        };
        let jobs = vec![
            AnyvertService::build_job(
                &e1,
                FileFormat::WebP,
                ConversionOptions::default(),
                policy.clone(),
            ),
            AnyvertService::build_job(&e2, FileFormat::WebP, ConversionOptions::default(), policy),
        ];

        let cancel = AtomicBool::new(false);
        let summary = svc.execute_batch_parallel(&jobs, 4, &cancel, |_| {});
        assert_eq!(summary.succeeded, 2);
        let p0 = summary.results[0].output_path.as_ref().unwrap();
        let p1 = summary.results[1].output_path.as_ref().unwrap();
        assert_ne!(p0, p1);
        assert!(p0.exists() && p1.exists());
    }

    #[test]
    fn combines_multiple_images_into_valid_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let i1 = dir.path().join("one.png");
        let i2 = dir.path().join("two.png");
        let out_pdf = dir.path().join("combined.pdf");
        write_sample_png(&i1, true);
        write_sample_png(&i2, false);

        let (size, warnings) = combine_images_to_pdf(&[i1, i2], &out_pdf, 85, None, false).unwrap();
        assert!(size > 200);
        assert!(warnings.iter().any(|w| w.code == "pdf_alpha_flattened"));
        let raw = fs::read(&out_pdf).unwrap();
        assert!(raw.starts_with(b"%PDF-1.4"));
        assert!(raw.windows(5).any(|w| w == b"%%EOF"));
        assert!(raw.windows(8).any(|w| w == b"/Count 2"));
    }

    #[test]
    fn merges_csv_with_header_dedup_and_text_files() {
        let dir = tempfile::tempdir().unwrap();
        let c1 = dir.path().join("c1.csv");
        let c2 = dir.path().join("c2.csv");
        let out_csv = dir.path().join("merged.csv");
        fs::write(&c1, "name,age\nAlice,30\n").unwrap();
        fs::write(&c2, "name,age\nBob,25\n").unwrap();

        merge_csv_files(&[c1, c2], &out_csv, true, false).unwrap();
        let csv_content = fs::read_to_string(&out_csv).unwrap();
        assert_eq!(
            csv_content.lines().collect::<Vec<_>>(),
            vec!["name,age", "Alice,30", "Bob,25"]
        );

        let t1 = dir.path().join("t1.txt");
        let t2 = dir.path().join("t2.txt");
        let out_txt = dir.path().join("merged.txt");
        fs::write(&t1, "hello").unwrap();
        fs::write(&t2, "world").unwrap();
        merge_text_files(&[t1, t2], &out_txt, false).unwrap();
        assert_eq!(fs::read_to_string(&out_txt).unwrap(), "hello\nworld");
    }

    #[test]
    fn global_format_selector_never_silently_modifies_incompatible_items() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("img.png");
        let pdf = dir.path().join("doc.pdf");
        write_sample_png(&png, false);
        fs::write(&pdf, b"%PDF-1.7\n").unwrap();

        let mut svc = AnyvertService::new();
        let mut entries = vec![
            svc.import_file(&png).unwrap(),
            svc.import_file(&pdf).unwrap(),
        ];
        let (applied, incompatible) = svc.apply_global_format(&mut entries, FileFormat::WebP);
        assert_eq!(applied, 1);
        assert_eq!(incompatible, 1);
        assert_eq!(entries[0].target_format, Some(FileFormat::WebP));
        assert_eq!(entries[1].target_format, None);
    }

    #[test]
    fn cancelled_batch_leaves_no_output_or_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("sample.png");
        let out_dir = dir.path().join("out");
        write_sample_png(&png, false);

        let mut svc = AnyvertService::new();
        let entry = svc.import_file(&png).unwrap();
        let job = AnyvertService::build_job(
            &entry,
            FileFormat::WebP,
            ConversionOptions::default(),
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                ..Default::default()
            },
        );
        let cancel = AtomicBool::new(true);
        let summary = svc.execute_batch(&[job], &cancel, |_| {});
        assert_eq!(summary.cancelled, 1);
        assert_eq!(summary.succeeded, 0);
        assert!(!out_dir.exists());
    }

    #[test]
    fn every_declared_convert_edge_resolves_and_matrix_is_consistent() {
        let svc = AnyvertService::new();
        let reg = svc.registry();
        let matrix = reg.compatibility_matrix();
        assert!(matrix.total_convert_edges > 600);
        assert_eq!(matrix.engines.len(), 10);
        for edge in &matrix.edges {
            assert!(
                reg.resolve_engine(Operation::Convert, edge.source, edge.target)
                    .is_ok(),
                "edge {} -> {} did not resolve",
                edge.source,
                edge.target
            );
        }
        // Verify Phase 4A/4B edges resolve to the right engines.
        for (src, dst, expected) in [
            (FileFormat::Svg, FileFormat::Pdf, "rust-vector-pdf"),
            (FileFormat::Dxf, FileFormat::Svg, "rust-vector-pdf"),
            (FileFormat::Jxl, FileFormat::Png, "rust-image"),
            (FileFormat::Stl, FileFormat::Obj, "rust-mesh3d"),
            (FileFormat::Glb, FileFormat::Stl, "rust-mesh3d"),
            (FileFormat::Shp, FileFormat::GeoJson, "rust-gis"),
            (FileFormat::Ttf, FileFormat::Woff, "rust-font"),
        ] {
            let info = reg
                .edge_info(Operation::Convert, src, dst)
                .unwrap_or_else(|| panic!("{src} -> {dst} edge missing"));
            assert_eq!(info.engine_id, expected);
        }
        // Verify TOML -> CSV and self-repack ZIP -> ZIP now actually execute!
        let dir = tempfile::tempdir().unwrap();
        let toml_path = dir.path().join("cfg.toml");
        fs::write(&toml_path, "name = \"AnyVert\"\nrole = \"toolbox\"\n").unwrap();
        let mut mut_svc = AnyvertService::new();
        let e = mut_svc.import_file(&toml_path).unwrap();
        let cancel = AtomicBool::new(false);
        let sum = mut_svc.execute_batch(
            &[AnyvertService::build_job(
                &e,
                FileFormat::Csv,
                ConversionOptions::default(),
                OutputPolicy::default(),
            )],
            &cancel,
            |_| {},
        );
        assert_eq!(sum.succeeded, 1);

        let f = dir.path().join("a.txt");
        fs::write(&f, b"hello").unwrap();
        let z = dir.path().join("a.zip");
        crate::create_zip(&[f], &z).unwrap();
        let ze = mut_svc.import_file(&z).unwrap();
        let zsum = mut_svc.execute_batch(
            &[AnyvertService::build_job(
                &ze,
                FileFormat::Zip,
                ConversionOptions::default(),
                OutputPolicy {
                    collision: CollisionPolicy::AutoRename,
                    ..Default::default()
                },
            )],
            &cancel,
            |_| {},
        );
        assert_eq!(zsum.succeeded, 1);

        // Base64 -> Base64 normalizes instead of decoding!
        let b64 = dir.path().join("data.b64");
        fs::write(&b64, "SGVsbG8g\nV29ybGQ=").unwrap();
        let be = mut_svc.import_file(&b64).unwrap();
        let bsum = mut_svc.execute_batch(
            &[AnyvertService::build_job(
                &be,
                FileFormat::Base64,
                ConversionOptions::default(),
                OutputPolicy {
                    collision: CollisionPolicy::AutoRename,
                    ..Default::default()
                },
            )],
            &cancel,
            |_| {},
        );
        assert_eq!(bsum.succeeded, 1);
        let b_out = fs::read_to_string(bsum.results[0].output_path.as_ref().unwrap()).unwrap();
        assert_eq!(b_out, "SGVsbG8gV29ybGQ=");
    }

    #[test]
    fn parallel_batch_respects_independent_per_file_options() {
        let dir = tempfile::tempdir().unwrap();
        let src_a = dir.path().join("a.png");
        let src_b = dir.path().join("b.png");
        let out_dir = dir.path().join("out");
        write_sample_png(&src_a, false);
        write_sample_png(&src_b, false);

        let mut svc = AnyvertService::new();
        let ea = svc.import_file(&src_a).unwrap();
        let eb = svc.import_file(&src_b).unwrap();
        let policy = OutputPolicy {
            output_dir: Some(out_dir),
            collision: CollisionPolicy::AutoRename,
            protect_source: true,
        };

        // File A: resize to 12px wide, rotate 90 deg -> 8x12
        // File B: original size (24x16), unrotated -> 24x16
        let jobs = vec![
            AnyvertService::build_job(
                &ea,
                FileFormat::Jpeg,
                ConversionOptions {
                    quality: Some(60),
                    width: Some(12),
                    rotate_deg: Some(90),
                    ..Default::default()
                },
                policy.clone(),
            ),
            AnyvertService::build_job(
                &eb,
                FileFormat::Png,
                ConversionOptions {
                    quality: Some(100),
                    width: None,
                    rotate_deg: None,
                    ..Default::default()
                },
                policy,
            ),
        ];

        let cancel = AtomicBool::new(false);
        let summary = svc.execute_batch_parallel(&jobs, 2, &cancel, |_| {});
        assert_eq!(summary.succeeded, 2);

        let res_a = summary.results.iter().find(|r| r.file_id == ea.id).unwrap();
        let res_b = summary.results.iter().find(|r| r.file_id == eb.id).unwrap();
        let img_a = image::open(res_a.output_path.as_ref().unwrap()).unwrap();
        let img_b = image::open(res_b.output_path.as_ref().unwrap()).unwrap();
        assert_eq!((img_a.width(), img_a.height()), (8, 12));
        assert_eq!((img_b.width(), img_b.height()), (24, 16));
    }

    #[test]
    fn strip_metadata_runs_before_commit_without_leaving_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("meta.png");
        let out_dir = dir.path().join("out");
        write_sample_png(&src, false);

        let mut svc = AnyvertService::new();
        let entry = svc.import_file(&src).unwrap();
        let job = AnyvertService::build_job(
            &entry,
            FileFormat::Jpeg,
            ConversionOptions {
                quality: Some(85),
                strip_metadata: true,
                ..Default::default()
            },
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        );
        let cancel = AtomicBool::new(false);
        let summary = svc.execute_batch(&[job], &cancel, |_| {});
        assert_eq!(summary.succeeded, 1);
        let out_path = summary.results[0].output_path.as_ref().unwrap();
        assert!(out_path.exists());
        let leftovers: Vec<_> = std::fs::read_dir(&out_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files leaked: {leftovers:?}");
    }

    #[test]
    fn batch_cancellation_and_failures_leave_zero_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("bad.json");
        let out_dir = dir.path().join("out");
        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::write(&src, "{not valid json").unwrap();

        let mut svc = AnyvertService::new();
        let entry = svc.import_file(&src).unwrap();
        let cancel_job = AnyvertService::build_job(
            &entry,
            FileFormat::Yaml,
            ConversionOptions::default(),
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        );
        let cancel = AtomicBool::new(true);
        let summary = svc.execute_batch(&[cancel_job], &cancel, |_| {});
        assert_eq!(summary.cancelled, 1);
        assert_eq!(summary.succeeded, 0);

        // Failing inside engine after AtomicStage::create must drop and delete the .tmp file.
        let bad_job = AnyvertService::build_job(
            &entry,
            FileFormat::Yaml,
            ConversionOptions::default(),
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        );
        let no_cancel = AtomicBool::new(false);
        let bad_summary = svc.execute_batch(&[bad_job], &no_cancel, |_| {});
        assert_eq!(bad_summary.failed, 1);

        let leftovers: Vec<_> = std::fs::read_dir(&out_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files leaked: {leftovers:?}");
    }
}

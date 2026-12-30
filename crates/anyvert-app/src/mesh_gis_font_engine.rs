use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, DEFAULT_MAX_MEMORY_FILE_BYTES, EngineCapability, EngineDescriptor,
    FileFormat, Operation, OperationSemantic, Result, read_file_bounded, read_to_string_bounded,
    to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use roxmltree::Document as XmlDoc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

// =========================================================================
// 1. 3D Triangle Mesh Engine (STL / OBJ / OFF / PLY / GLTF / GLB / 3MF)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshInfo {
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub min_bounds: [f32; 3],
    pub max_bounds: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct TriangleMesh {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[usize; 3]>,
}

pub struct Mesh3dEngine;

impl Mesh3dEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for Mesh3dEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for Mesh3dEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let fmts = [
            FileFormat::Stl,
            FileFormat::Obj,
            FileFormat::Off,
            FileFormat::Ply,
            FileFormat::Gltf,
            FileFormat::Glb,
            FileFormat::ThreeMf,
        ];
        let mut edges = Vec::new();
        for &src in &fmts {
            for &dst in &fmts {
                edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::GeometryConvert,
                    fidelity: if matches!(
                        src,
                        FileFormat::Obj | FileFormat::Gltf | FileFormat::Glb | FileFormat::ThreeMf
                    ) && dst != src
                    {
                        ConversionFidelity::WithLimitations
                    } else {
                        ConversionFidelity::Lossless
                    },
                    notes: Some(if dst == FileFormat::Stl {
                        "Exports binary STL triangle mesh (no materials/UVs)".to_string()
                    } else if dst == FileFormat::Glb {
                        "Exports binary glTF 2.0 triangle mesh".to_string()
                    } else if dst == FileFormat::Gltf {
                        "Exports embedded glTF 2.0 JSON triangle mesh".to_string()
                    } else if dst == FileFormat::ThreeMf {
                        "Exports 3MF (ZIP + XML) triangle mesh".to_string()
                    } else {
                        "Pure-Rust triangle mesh conversion".to_string()
                    }),
                });
            }
        }
        EngineDescriptor {
            id: "rust-mesh3d".to_string(),
            name: "Pure-Rust 3D Mesh Engine (STL / OBJ / OFF / PLY / GLTF / GLB / 3MF)".to_string(),
            version: "0.2.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: fmts.to_vec(),
                output_formats: fmts.to_vec(),
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Preserves triangle geometry/positions; materials, textures, UVs, and animations are not preserved."
                        .to_string(),
                ],
            }],
            limitations: vec!["100% pure Rust — zero external CAD tools required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let raw = read_file_bounded(
            &job.source_path,
            DEFAULT_MAX_MEMORY_FILE_BYTES,
            "3D mesh file",
        )?;
        let mesh = parse_mesh_bytes(&job.source_path, job.source_format, &raw)?;

        let mut warnings = Vec::new();
        if matches!(
            job.source_format,
            FileFormat::Obj | FileFormat::Gltf | FileFormat::Glb | FileFormat::ThreeMf
        ) && job.target_format != job.source_format
        {
            warnings.push(ConversionWarning::info(
                "mesh_geometry_only",
                "Only triangle geometry is exported; materials, normals, UVs, textures, and animations are dropped.",
            ));
        }

        match job.target_format {
            FileFormat::Stl => {
                fs::write(staging_path, write_stl_binary(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Obj => {
                fs::write(staging_path, write_obj(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Off => {
                fs::write(staging_path, write_off(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Ply => {
                fs::write(staging_path, write_ply_ascii(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Gltf => {
                fs::write(staging_path, write_gltf_embedded(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Glb => {
                fs::write(staging_path, write_glb(&mesh))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::ThreeMf => {
                write_3mf(&mesh, staging_path)?;
            }
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "unsupported 3D output".to_string(),
                });
            }
        }
        Ok(warnings)
    }
}

fn parse_mesh_bytes(path: &Path, fmt: FileFormat, raw: &[u8]) -> Result<TriangleMesh> {
    match fmt {
        FileFormat::Stl => parse_stl(path, raw),
        FileFormat::Obj => Ok(parse_obj(&String::from_utf8_lossy(raw))),
        FileFormat::Off => parse_off(path, &String::from_utf8_lossy(raw)),
        FileFormat::Ply => parse_ply(path, raw),
        FileFormat::Gltf => parse_gltf_json(path, &String::from_utf8_lossy(raw)),
        FileFormat::Glb => parse_glb(path, raw),
        FileFormat::ThreeMf => parse_3mf(path),
        other => Err(AnyvertError::UnsupportedConversion {
            from: other.display_name().to_string(),
            to: "mesh".to_string(),
            reason: "unsupported 3D input".to_string(),
        }),
    }
}

pub fn inspect_mesh(path: &Path, fmt: FileFormat) -> Result<MeshInfo> {
    let raw = read_file_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "3D mesh file")?;
    let mesh = parse_mesh_bytes(path, fmt, &raw)?;
    let mut min_b = [f32::INFINITY; 3];
    let mut max_b = [f32::NEG_INFINITY; 3];
    for v in &mesh.vertices {
        for axis in 0..3 {
            min_b[axis] = min_b[axis].min(v[axis]);
            max_b[axis] = max_b[axis].max(v[axis]);
        }
    }
    if mesh.vertices.is_empty() {
        min_b = [0.0; 3];
        max_b = [0.0; 3];
    }
    Ok(MeshInfo {
        vertex_count: mesh.vertices.len(),
        triangle_count: mesh.triangles.len(),
        min_bounds: min_b,
        max_bounds: max_b,
    })
}

fn parse_stl(path: &Path, raw: &[u8]) -> Result<TriangleMesh> {
    if raw.len() >= 84 {
        let count = u32::from_le_bytes([raw[80], raw[81], raw[82], raw[83]]) as usize;
        if let Some(expected) = count.checked_mul(50).and_then(|n| n.checked_add(84))
            && expected == raw.len()
        {
            let mut vertices = Vec::with_capacity(count * 3);
            let mut triangles = Vec::with_capacity(count);
            for t in 0..count {
                let base = 84 + t * 50 + 12; // skip normal
                let base_v = vertices.len();
                for k in 0..3 {
                    let o = base + k * 12;
                    let x = f32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
                    let y = f32::from_le_bytes([raw[o + 4], raw[o + 5], raw[o + 6], raw[o + 7]]);
                    let z = f32::from_le_bytes([raw[o + 8], raw[o + 9], raw[o + 10], raw[o + 11]]);
                    vertices.push([x, y, z]);
                }
                triangles.push([base_v, base_v + 1, base_v + 2]);
            }
            return Ok(TriangleMesh {
                vertices,
                triangles,
            });
        }
    }
    // ASCII STL fallback
    let text = String::from_utf8_lossy(raw);
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut tri = Vec::with_capacity(3);
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("vertex") {
            let nums: Vec<f32> = rest
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if nums.len() == 3 {
                tri.push(vertices.len());
                vertices.push([nums[0], nums[1], nums[2]]);
                if tri.len() == 3 {
                    triangles.push([tri[0], tri[1], tri[2]]);
                    tri.clear();
                }
            }
        }
    }
    if triangles.is_empty() && !text.contains("solid") {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid STL file".to_string(),
        });
    }
    Ok(TriangleMesh {
        vertices,
        triangles,
    })
}

fn parse_obj(text: &str) -> TriangleMesh {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("v ") {
            let nums: Vec<f32> = rest
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if nums.len() >= 3 {
                vertices.push([nums[0], nums[1], nums[2]]);
            }
        } else if let Some(rest) = t.strip_prefix("f ") {
            let idxs: Vec<usize> = rest
                .split_whitespace()
                .filter_map(|tok| tok.split('/').next()?.parse::<isize>().ok())
                .filter_map(|i| {
                    if i > 0 {
                        Some((i - 1) as usize)
                    } else if i < 0 {
                        vertices.len().checked_add_signed(i)
                    } else {
                        None
                    }
                })
                .collect();
            for w in idxs.windows(2).skip(1) {
                triangles.push([idxs[0], w[0], w[1]]);
            }
        }
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

fn parse_off(path: &Path, text: &str) -> Result<TriangleMesh> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    let Some((first, rest)) = lines.split_first() else {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "empty OFF file".to_string(),
        });
    };
    let (counts_line, data_lines) = if *first == "OFF" || *first == "COFF" {
        let (c, d) = rest.split_first().ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "missing OFF counts header".to_string(),
        })?;
        (*c, d)
    } else if let Some(after) = first.strip_prefix("OFF") {
        (after, rest)
    } else {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "missing OFF header".to_string(),
        });
    };
    let counts: Vec<usize> = counts_line
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();
    if counts.len() < 2 || data_lines.len() < counts[0] + counts[1] {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid OFF vertex/face counts".to_string(),
        });
    }
    let nv = counts[0];
    let nf = counts[1];
    if nv > data_lines.len() || nf > data_lines.len().saturating_sub(nv) {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "OFF vertex/face counts exceed available lines".to_string(),
        });
    }
    let mut vertices = Vec::with_capacity(nv.min(1_000_000));
    for l in &data_lines[..nv] {
        let p: Vec<f32> = l
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if p.len() >= 3 {
            vertices.push([p[0], p[1], p[2]]);
        }
    }
    let mut triangles = Vec::new();
    for l in &data_lines[nv..nv + nf] {
        let nums: Vec<usize> = l
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if nums.len() >= 4 && nums[0] >= 3 {
            let poly = &nums[1..=nums[0].min(nums.len() - 1)];
            for w in poly.windows(2).skip(1) {
                triangles.push([poly[0], w[0], w[1]]);
            }
        }
    }
    Ok(TriangleMesh {
        vertices,
        triangles,
    })
}

fn write_stl_binary(mesh: &TriangleMesh) -> Vec<u8> {
    let mut buf = Vec::with_capacity(84 + mesh.triangles.len() * 50);
    let mut header = [0u8; 80];
    header[..20].copy_from_slice(b"AnyVerto Binary STL ");
    buf.extend_from_slice(&header);
    buf.extend_from_slice(&(mesh.triangles.len() as u32).to_le_bytes());
    for &[i0, i1, i2] in &mesh.triangles {
        let v0 = mesh.vertices.get(i0).copied().unwrap_or([0.0; 3]);
        let v1 = mesh.vertices.get(i1).copied().unwrap_or([0.0; 3]);
        let v2 = mesh.vertices.get(i2).copied().unwrap_or([0.0; 3]);
        let n = face_normal(v0, v1, v2);
        for v in [n, v0, v1, v2] {
            for c in v {
                buf.extend_from_slice(&c.to_le_bytes());
            }
        }
        buf.extend_from_slice(&0u16.to_le_bytes());
    }
    buf
}

fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let nx = u[1] * v[2] - u[2] * v[1];
    let ny = u[2] * v[0] - u[0] * v[2];
    let nz = u[0] * v[1] - u[1] * v[0];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if len > 1e-12 {
        [nx / len, ny / len, nz / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}

fn write_obj(mesh: &TriangleMesh) -> String {
    let mut out = String::from("# Exported by AnyVerto\n");
    for [x, y, z] in &mesh.vertices {
        out.push_str(&format!("v {x} {y} {z}\n"));
    }
    for [a, b, c] in &mesh.triangles {
        out.push_str(&format!("f {} {} {}\n", a + 1, b + 1, c + 1));
    }
    out
}

fn write_off(mesh: &TriangleMesh) -> String {
    let mut out = format!("OFF\n{} {} 0\n", mesh.vertices.len(), mesh.triangles.len());
    for [x, y, z] in &mesh.vertices {
        out.push_str(&format!("{x} {y} {z}\n"));
    }
    for [a, b, c] in &mesh.triangles {
        out.push_str(&format!("3 {a} {b} {c}\n"));
    }
    out
}

fn parse_ply(path: &Path, raw: &[u8]) -> Result<TriangleMesh> {
    let text = String::from_utf8_lossy(raw);
    let mut lines = text.lines();
    let mut nv = 0usize;
    let mut nf = 0usize;
    let mut is_ascii = true;
    let mut header_end = 0usize;
    let mut in_vertex = false;
    let mut vertex_props = 0usize;

    for line in &mut lines {
        header_end += line.len() + 1;
        let t = line.trim();
        if t == "end_header" {
            break;
        }
        if t.starts_with("format binary") {
            is_ascii = false;
        } else if let Some(rest) = t.strip_prefix("element vertex ") {
            nv = rest.trim().parse().unwrap_or(0);
            in_vertex = true;
        } else if let Some(rest) = t.strip_prefix("element face ") {
            nf = rest.trim().parse().unwrap_or(0);
            in_vertex = false;
        } else if t.starts_with("element ") {
            in_vertex = false;
        } else if in_vertex && t.starts_with("property ") {
            vertex_props += 1;
        }
    }

    if is_ascii {
        let mut vertices = Vec::with_capacity(nv.min(1_000_000));
        for _ in 0..nv {
            let Some(line) = lines.next() else {
                break;
            };
            let p: Vec<f32> = line
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if p.len() >= 3 {
                vertices.push([p[0], p[1], p[2]]);
            }
        }
        let mut triangles = Vec::new();
        for _ in 0..nf {
            let Some(line) = lines.next() else {
                break;
            };
            let nums: Vec<usize> = line
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if nums.len() >= 4 && nums[0] >= 3 {
                let poly = &nums[1..=nums[0].min(nums.len() - 1)];
                for w in poly.windows(2).skip(1) {
                    triangles.push([poly[0], w[0], w[1]]);
                }
            }
        }
        Ok(TriangleMesh {
            vertices,
            triangles,
        })
    } else {
        // Binary little-endian fast path for float32 xyz vertices + uchar-count uint32 faces.
        let marker = b"end_header\n";
        let start = raw
            .windows(marker.len())
            .position(|w| w == marker)
            .map(|p| p + marker.len())
            .or_else(|| {
                let crlf = b"end_header\r\n";
                raw.windows(crlf.len())
                    .position(|w| w == crlf)
                    .map(|p| p + crlf.len())
            })
            .unwrap_or(header_end.min(raw.len()));
        let mut cur = start;
        let stride = vertex_props.max(3).saturating_mul(4);
        let max_verts = raw.len().saturating_sub(cur) / stride.max(12);
        let safe_nv = nv.min(max_verts);
        let mut vertices = Vec::with_capacity(safe_nv.min(1_000_000));
        for _ in 0..safe_nv {
            let (Some(x), Some(y), Some(z)) = (
                read_f32_le(raw, cur),
                read_f32_le(raw, cur + 4),
                read_f32_le(raw, cur + 8),
            ) else {
                break;
            };
            vertices.push([x, y, z]);
            cur += stride;
        }
        let mut triangles = Vec::new();
        for _ in 0..nf {
            if cur >= raw.len() {
                break;
            }
            let count = raw[cur] as usize;
            cur += 1;
            if cur.checked_add(count * 4).is_none_or(|end| end > raw.len()) {
                break;
            }
            let mut poly = Vec::with_capacity(count);
            for _ in 0..count {
                let Some(v) = read_u32_le(raw, cur) else {
                    break;
                };
                poly.push(v as usize);
                cur += 4;
            }
            for w in poly.windows(2).skip(1) {
                triangles.push([poly[0], w[0], w[1]]);
            }
        }
        if vertices.is_empty() {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "invalid or unsupported binary PLY layout".to_string(),
            });
        }
        Ok(TriangleMesh {
            vertices,
            triangles,
        })
    }
}

fn write_ply_ascii(mesh: &TriangleMesh) -> String {
    let mut out = format!(
        "ply\nformat ascii 1.0\ncomment Exported by AnyVerto\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nelement face {}\nproperty list uchar int vertex_indices\nend_header\n",
        mesh.vertices.len(),
        mesh.triangles.len()
    );
    for [x, y, z] in &mesh.vertices {
        out.push_str(&format!("{x} {y} {z}\n"));
    }
    for [a, b, c] in &mesh.triangles {
        out.push_str(&format!("3 {a} {b} {c}\n"));
    }
    out
}

fn build_gltf_payload(mesh: &TriangleMesh) -> (Value, Vec<u8>) {
    let mut bin = Vec::with_capacity(mesh.vertices.len() * 12 + mesh.triangles.len() * 12);
    let mut min_b = [f32::INFINITY; 3];
    let mut max_b = [f32::NEG_INFINITY; 3];
    for v in &mesh.vertices {
        for axis in 0..3 {
            min_b[axis] = min_b[axis].min(v[axis]);
            max_b[axis] = max_b[axis].max(v[axis]);
            bin.extend_from_slice(&v[axis].to_le_bytes());
        }
    }
    if mesh.vertices.is_empty() {
        min_b = [0.0; 3];
        max_b = [0.0; 3];
    }
    let v_byte_len = bin.len();
    for tri in &mesh.triangles {
        for &idx in tri {
            bin.extend_from_slice(&(idx as u32).to_le_bytes());
        }
    }
    let i_byte_len = bin.len() - v_byte_len;
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }

    let doc = json!({
        "asset": { "version": "2.0", "generator": "AnyVerto" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0 }],
        "meshes": [{
            "primitives": [{
                "attributes": { "POSITION": 0 },
                "indices": 1,
                "mode": 4
            }]
        }],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": mesh.vertices.len(),
                "type": "VEC3",
                "min": min_b,
                "max": max_b
            },
            {
                "bufferView": 1,
                "componentType": 5125,
                "count": mesh.triangles.len() * 3,
                "type": "SCALAR"
            }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": 0, "byteLength": v_byte_len },
            { "buffer": 0, "byteOffset": v_byte_len, "byteLength": i_byte_len }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    (doc, bin)
}

fn write_gltf_embedded(mesh: &TriangleMesh) -> String {
    let (mut doc, bin) = build_gltf_payload(mesh);
    let uri = format!(
        "data:application/octet-stream;base64,{}",
        BASE64_STD.encode(&bin)
    );
    if let Some(buf) = doc["buffers"].get_mut(0) {
        buf["uri"] = Value::String(uri);
    }
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

fn write_glb(mesh: &TriangleMesh) -> Vec<u8> {
    let (doc, bin) = build_gltf_payload(mesh);
    let mut json_bytes = serde_json::to_vec(&doc).unwrap_or_default();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total_len as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // "JSON"
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes()); // "BIN\0"
    out.extend_from_slice(&bin);
    out
}

fn parse_glb(path: &Path, raw: &[u8]) -> Result<TriangleMesh> {
    if raw.len() < 20 || &raw[0..4] != b"glTF" {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid GLB header".to_string(),
        });
    }
    let mut pos = 12usize;
    let mut json_slice: Option<&[u8]> = None;
    let mut bin_slice: Option<&[u8]> = None;
    while let (Some(len_u32), Some(kind)) = (read_u32_le(raw, pos), read_u32_le(raw, pos + 4)) {
        let len = len_u32 as usize;
        pos += 8;
        if pos.checked_add(len).is_none_or(|end| end > raw.len()) {
            break;
        }
        match kind {
            0x4E4F534A => json_slice = Some(&raw[pos..pos + len]),
            0x004E4942 => bin_slice = Some(&raw[pos..pos + len]),
            _ => {}
        }
        pos += len;
    }
    let json_bytes = json_slice.ok_or_else(|| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: "GLB missing JSON chunk".to_string(),
    })?;
    let val: Value = serde_json::from_slice(json_bytes).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid GLB JSON: {e}"),
    })?;
    extract_gltf_mesh(path, &val, bin_slice.unwrap_or(&[]))
}

fn parse_gltf_json(path: &Path, txt: &str) -> Result<TriangleMesh> {
    let txt = txt.strip_prefix('\u{feff}').unwrap_or(txt);
    let val: Value = serde_json::from_str(txt).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid glTF JSON: {e}"),
    })?;
    let mut embedded_bin = Vec::new();
    if let Some(uri) = val
        .get("buffers")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|b| b.get("uri"))
        .and_then(Value::as_str)
        && let Some((_, b64)) = uri.split_once("base64,")
    {
        embedded_bin = BASE64_STD
            .decode(b64)
            .map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: format!("invalid embedded glTF buffer: {e}"),
            })?;
    }
    extract_gltf_mesh(path, &val, &embedded_bin)
}

fn extract_gltf_mesh(path: &Path, val: &Value, bin: &[u8]) -> Result<TriangleMesh> {
    let prim = val
        .pointer("/meshes/0/primitives/0")
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "glTF contains no mesh primitive".to_string(),
        })?;
    let pos_acc_idx = prim
        .pointer("/attributes/POSITION")
        .and_then(Value::as_u64)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "glTF primitive missing POSITION attribute".to_string(),
        })? as usize;
    let accessors = val
        .get("accessors")
        .and_then(Value::as_array)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "glTF missing accessors".to_string(),
        })?;
    let views = val
        .get("bufferViews")
        .and_then(Value::as_array)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "glTF missing bufferViews".to_string(),
        })?;
    let pos_acc = accessors
        .get(pos_acc_idx)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("glTF POSITION accessor index {pos_acc_idx} out of range"),
        })?;
    let pos_view_idx = pos_acc["bufferView"].as_u64().unwrap_or(0) as usize;
    let pos_view = views
        .get(pos_view_idx)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("glTF POSITION bufferView index {pos_view_idx} out of range"),
        })?;
    let pos_count = pos_acc["count"].as_u64().unwrap_or(0) as usize;
    let pos_off = (pos_view["byteOffset"].as_u64().unwrap_or(0) as usize)
        .saturating_add(pos_acc["byteOffset"].as_u64().unwrap_or(0) as usize);
    let max_pos_count = bin.len().saturating_sub(pos_off) / 12;
    let safe_pos_count = pos_count.min(max_pos_count);

    let mut vertices = Vec::with_capacity(safe_pos_count.min(1_000_000));
    for i in 0..safe_pos_count {
        let Some(o) = i.checked_mul(12).and_then(|d| pos_off.checked_add(d)) else {
            break;
        };
        let (Some(x), Some(y), Some(z)) = (
            read_f32_le(bin, o),
            read_f32_le(bin, o + 4),
            read_f32_le(bin, o + 8),
        ) else {
            break;
        };
        vertices.push([x, y, z]);
    }

    let mut triangles = Vec::new();
    if let Some(idx_acc_idx) = prim.get("indices").and_then(Value::as_u64) {
        let idx_acc =
            accessors
                .get(idx_acc_idx as usize)
                .ok_or_else(|| AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: format!("glTF indices accessor index {idx_acc_idx} out of range"),
                })?;
        let idx_view_idx = idx_acc["bufferView"].as_u64().unwrap_or(0) as usize;
        let idx_view = views
            .get(idx_view_idx)
            .ok_or_else(|| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: format!("glTF indices bufferView index {idx_view_idx} out of range"),
            })?;
        let idx_count = idx_acc["count"].as_u64().unwrap_or(0) as usize;
        let comp = idx_acc["componentType"].as_u64().unwrap_or(5125);
        let elem_bytes = if comp == 5123 { 2 } else { 4 };
        let idx_off = (idx_view["byteOffset"].as_u64().unwrap_or(0) as usize)
            .saturating_add(idx_acc["byteOffset"].as_u64().unwrap_or(0) as usize);
        let max_idx_count = bin.len().saturating_sub(idx_off) / elem_bytes;
        let safe_idx_count = idx_count.min(max_idx_count);
        let mut indices = Vec::with_capacity(safe_idx_count.min(3_000_000));
        match comp {
            5123 => {
                for i in 0..safe_idx_count {
                    let Some(o) = i.checked_mul(2).and_then(|d| idx_off.checked_add(d)) else {
                        break;
                    };
                    if let Some(slice) = bin.get(o..o + 2) {
                        indices.push(u16::from_le_bytes([slice[0], slice[1]]) as usize);
                    }
                }
            }
            _ => {
                for i in 0..safe_idx_count {
                    let Some(o) = i.checked_mul(4).and_then(|d| idx_off.checked_add(d)) else {
                        break;
                    };
                    if let Some(idx) = read_u32_le(bin, o) {
                        indices.push(idx as usize);
                    }
                }
            }
        }
        for c in indices.as_chunks::<3>().0 {
            triangles.push([c[0], c[1], c[2]]);
        }
    } else {
        for i in (0..vertices.len()).step_by(3) {
            if i + 2 < vertices.len() {
                triangles.push([i, i + 1, i + 2]);
            }
        }
    }
    Ok(TriangleMesh {
        vertices,
        triangles,
    })
}

fn parse_3mf(path: &Path) -> Result<TriangleMesh> {
    let file = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid 3MF archive: {e}"),
    })?;
    let mut xml = String::new();
    for i in 0..zip.len() {
        if let Ok(mut entry) = zip.by_index(i)
            && entry
                .name()
                .is_ok_and(|n| n.to_ascii_lowercase().ends_with(".model"))
        {
            entry
                .read_to_string(&mut xml)
                .map_err(|e| AnyvertError::io(path, e))?;
            break;
        }
    }
    if xml.is_empty() {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "3MF archive contains no .model XML".to_string(),
        });
    }
    let doc = XmlDoc::parse(&xml).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid 3MF model XML: {e}"),
    })?;
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for n in doc.descendants() {
        if n.has_tag_name("vertex") {
            let x = n.attribute("x").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let y = n.attribute("y").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let z = n.attribute("z").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            vertices.push([x, y, z]);
        } else if n.has_tag_name("triangle") {
            let v1 = n.attribute("v1").and_then(|s| s.parse().ok()).unwrap_or(0);
            let v2 = n.attribute("v2").and_then(|s| s.parse().ok()).unwrap_or(0);
            let v3 = n.attribute("v3").and_then(|s| s.parse().ok()).unwrap_or(0);
            triangles.push([v1, v2, v3]);
        }
    }
    Ok(TriangleMesh {
        vertices,
        triangles,
    })
}

fn write_3mf(mesh: &TriangleMesh, dst: &Path) -> Result<()> {
    let mut model = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n  <resources><object id=\"1\" type=\"model\"><mesh><vertices>\n",
    );
    for [x, y, z] in &mesh.vertices {
        model.push_str(&format!("    <vertex x=\"{x}\" y=\"{y}\" z=\"{z}\"/>\n"));
    }
    model.push_str("  </vertices><triangles>\n");
    for [a, b, c] in &mesh.triangles {
        model.push_str(&format!(
            "    <triangle v1=\"{a}\" v2=\"{b}\" v3=\"{c}\"/>\n"
        ));
    }
    model.push_str(
        "  </triangles></mesh></object></resources>\n  <build><item objectid=\"1\"/></build>\n</model>\n",
    );
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/></Types>";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\"/></Relationships>";

    let file = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, body) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", rels),
        ("3D/3dmodel.model", model.as_str()),
    ] {
        zip.start_file(name, opts)
            .map_err(|e| AnyvertError::ImageError {
                path: dst.to_path_buf(),
                message: e.to_string(),
            })?;
        zip.write_all(body.as_bytes())
            .map_err(|e| AnyvertError::io(dst, e))?;
    }
    zip.finish().map_err(|e| AnyvertError::ImageError {
        path: dst.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok(())
}

// =========================================================================
// 2. GIS / Geospatial Vector Engine (GeoJSON <-> GPX <-> KML <-> KMZ)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GisInfo {
    pub crs: String,
    pub point_count: usize,
    pub line_count: usize,
    pub min_lon: Option<f64>,
    pub max_lon: Option<f64>,
    pub min_lat: Option<f64>,
    pub max_lat: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct GisFeature {
    pub name: Option<String>,
    pub coords: Vec<(f64, f64, Option<f64>)>, // (lon, lat, ele)
    pub is_line: bool,
}

pub struct GisVectorEngine;

impl GisVectorEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for GisVectorEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for GisVectorEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let inputs = [
            FileFormat::GeoJson,
            FileFormat::Gpx,
            FileFormat::Kml,
            FileFormat::Kmz,
            FileFormat::Shp,
        ];
        let outputs = [
            FileFormat::GeoJson,
            FileFormat::Gpx,
            FileFormat::Kml,
            FileFormat::Kmz,
        ];
        let mut edges = Vec::new();
        for &src in &inputs {
            for &dst in &outputs {
                edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::GeospatialConvert,
                    fidelity: ConversionFidelity::WithLimitations,
                    notes: Some(if src == FileFormat::Shp {
                        "Read-only ESRI Shapefile geometry; checks sibling .prj sidecar".to_string()
                    } else {
                        "WGS84 (EPSG:4326) points & linestrings/tracks".to_string()
                    }),
                });
            }
        }
        EngineDescriptor {
            id: "rust-gis".to_string(),
            name: "Pure-Rust GIS Vector Engine (GeoJSON / GPX / KML / KMZ / SHP)".to_string(),
            version: "0.2.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: inputs.to_vec(),
                output_formats: outputs.to_vec(),
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Assumes WGS84 (EPSG:4326) lon/lat coordinates; polygons flatten to outer ring."
                        .to_string(),
                    "ESRI Shapefile (.shp) is read-only geometry (DBF attributes not imported yet)."
                        .to_string(),
                ],
            }],
            limitations: vec!["100% pure Rust — zero GDAL/OGR required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let features = read_gis_features(&job.source_path, job.source_format)?;
        match job.target_format {
            FileFormat::GeoJson => {
                fs::write(staging_path, write_geojson(&features))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Gpx => {
                fs::write(staging_path, write_gpx(&features))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Kml => {
                fs::write(staging_path, write_kml(&features))
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            FileFormat::Kmz => {
                let kml = write_kml(&features);
                let file =
                    File::create(staging_path).map_err(|e| AnyvertError::io(staging_path, e))?;
                let mut zip = ZipWriter::new(file);
                let opts =
                    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
                zip.start_file("doc.kml", opts)
                    .map_err(|e| AnyvertError::ImageError {
                        path: staging_path.to_path_buf(),
                        message: e.to_string(),
                    })?;
                zip.write_all(kml.as_bytes())
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
                zip.finish().map_err(|e| AnyvertError::ImageError {
                    path: staging_path.to_path_buf(),
                    message: e.to_string(),
                })?;
            }
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "unsupported GIS output".to_string(),
                });
            }
        }
        let mut warnings = vec![ConversionWarning::info(
            "crs_wgs84",
            "Coordinates preserved in WGS84 (EPSG:4326).",
        )];
        if job.source_format == FileFormat::Shp {
            let prj = job.source_path.with_extension("prj");
            if prj.exists() {
                warnings.push(ConversionWarning::warning(
                    "shp_prj_sidecar_present",
                    "Detected sibling .prj CRS file; coordinates are copied verbatim without reprojection.",
                ));
            } else {
                warnings.push(ConversionWarning::warning(
                    "shp_missing_prj",
                    "No sibling .prj CRS file found; assuming WGS84 (EPSG:4326).",
                ));
            }
        }
        Ok(warnings)
    }
}

pub fn inspect_gis(path: &Path, fmt: FileFormat) -> Result<GisInfo> {
    let features = read_gis_features(path, fmt)?;
    let mut point_count = 0usize;
    let mut line_count = 0usize;
    let mut min_lon: Option<f64> = None;
    let mut max_lon: Option<f64> = None;
    let mut min_lat: Option<f64> = None;
    let mut max_lat: Option<f64> = None;
    for f in &features {
        if f.is_line {
            line_count += 1;
        } else {
            point_count += 1;
        }
        for &(lon, lat, _) in &f.coords {
            min_lon = Some(min_lon.map_or(lon, |m| m.min(lon)));
            max_lon = Some(max_lon.map_or(lon, |m| m.max(lon)));
            min_lat = Some(min_lat.map_or(lat, |m| m.min(lat)));
            max_lat = Some(max_lat.map_or(lat, |m| m.max(lat)));
        }
    }
    Ok(GisInfo {
        crs: "EPSG:4326 (WGS84)".to_string(),
        point_count,
        line_count,
        min_lon,
        max_lon,
        min_lat,
        max_lat,
    })
}

fn read_gis_features(path: &Path, fmt: FileFormat) -> Result<Vec<GisFeature>> {
    match fmt {
        FileFormat::GeoJson => {
            let txt = read_to_string_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "GeoJSON file")?;
            parse_geojson(path, &txt)
        }
        FileFormat::Gpx => {
            let txt = read_to_string_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "GPX file")?;
            parse_gpx(path, &txt)
        }
        FileFormat::Kml => {
            let txt = read_to_string_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "KML file")?;
            parse_kml(path, &txt)
        }
        FileFormat::Kmz => {
            let ext = anyvert_core::to_extended_length_path(path);
            let file = File::open(&ext).map_err(|e| AnyvertError::io(path, e))?;
            let mut zip = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: format!("invalid KMZ archive: {e}"),
            })?;
            for i in 0..zip.len() {
                if let Ok(entry) = zip.by_index(i)
                    && entry
                        .name()
                        .is_ok_and(|n| n.to_ascii_lowercase().ends_with(".kml"))
                {
                    let mut kml = String::new();
                    entry
                        .take(DEFAULT_MAX_MEMORY_FILE_BYTES + 1)
                        .read_to_string(&mut kml)
                        .map_err(|e| AnyvertError::io(path, e))?;
                    if kml.len() as u64 > DEFAULT_MAX_MEMORY_FILE_BYTES {
                        return Err(AnyvertError::InvalidOption {
                            name: "file_size".to_string(),
                            reason: "KMZ embedded KML exceeds in-memory limit".to_string(),
                        });
                    }
                    return parse_kml(path, &kml);
                }
            }
            Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "KMZ archive contains no .kml document".to_string(),
            })
        }
        FileFormat::Shp => {
            let raw = read_file_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "Shapefile")?;
            parse_shapefile(path, &raw)
        }
        other => Err(AnyvertError::InvalidOption {
            name: "format".to_string(),
            reason: format!("unsupported GIS input: {}", other.display_name()),
        }),
    }
}

fn parse_geojson(path: &Path, txt: &str) -> Result<Vec<GisFeature>> {
    let txt = txt.strip_prefix('\u{feff}').unwrap_or(txt);
    let val: Value = serde_json::from_str(txt).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid GeoJSON: {e}"),
    })?;
    let mut features = Vec::new();
    let list: Vec<&Value> = if let Some(arr) = val.get("features").and_then(Value::as_array) {
        arr.iter().collect()
    } else {
        vec![&val]
    };
    for feat in list {
        let name = feat
            .get("properties")
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let geom = feat.get("geometry").unwrap_or(feat);
        let gtype = geom.get("type").and_then(Value::as_str).unwrap_or("");
        let Some(coords) = geom.get("coordinates") else {
            continue;
        };
        match gtype {
            "Point" => {
                if let Some(c) = parse_coord_val(coords) {
                    features.push(GisFeature {
                        name,
                        coords: vec![c],
                        is_line: false,
                    });
                }
            }
            "LineString" => {
                let pts = coords
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(parse_coord_val)
                    .collect();
                features.push(GisFeature {
                    name,
                    coords: pts,
                    is_line: true,
                });
            }
            "Polygon" => {
                if let Some(ring) = coords.as_array().and_then(|a| a.first()) {
                    let pts = ring
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(parse_coord_val)
                        .collect();
                    features.push(GisFeature {
                        name,
                        coords: pts,
                        is_line: true,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(features)
}

fn parse_coord_val(v: &Value) -> Option<(f64, f64, Option<f64>)> {
    let arr = v.as_array()?;
    let lon = arr.first()?.as_f64()?;
    let lat = arr.get(1)?.as_f64()?;
    let ele = arr.get(2).and_then(Value::as_f64);
    Some((lon, lat, ele))
}

fn parse_gpx(path: &Path, xml: &str) -> Result<Vec<GisFeature>> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let doc = XmlDoc::parse(xml).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid GPX XML: {e}"),
    })?;
    let mut features = Vec::new();
    for node in doc.descendants() {
        if node.has_tag_name("wpt") {
            if let (Some(lat), Some(lon)) = (
                node.attribute("lat").and_then(|s| s.parse().ok()),
                node.attribute("lon").and_then(|s| s.parse().ok()),
            ) {
                let name = node
                    .children()
                    .find(|c| c.has_tag_name("name"))
                    .and_then(|c| c.text())
                    .map(str::to_string);
                let ele = node
                    .children()
                    .find(|c| c.has_tag_name("ele"))
                    .and_then(|c| c.text())
                    .and_then(|s| s.trim().parse().ok());
                features.push(GisFeature {
                    name,
                    coords: vec![(lon, lat, ele)],
                    is_line: false,
                });
            }
        } else if node.has_tag_name("trk") {
            let name = node
                .children()
                .find(|c| c.has_tag_name("name"))
                .and_then(|c| c.text())
                .map(str::to_string);
            let mut pts = Vec::new();
            for pt in node.descendants().filter(|d| d.has_tag_name("trkpt")) {
                if let (Some(lat), Some(lon)) = (
                    pt.attribute("lat").and_then(|s| s.parse().ok()),
                    pt.attribute("lon").and_then(|s| s.parse().ok()),
                ) {
                    let ele = pt
                        .children()
                        .find(|c| c.has_tag_name("ele"))
                        .and_then(|c| c.text())
                        .and_then(|s| s.trim().parse().ok());
                    pts.push((lon, lat, ele));
                }
            }
            if !pts.is_empty() {
                features.push(GisFeature {
                    name,
                    coords: pts,
                    is_line: true,
                });
            }
        }
    }
    Ok(features)
}

fn parse_kml(path: &Path, xml: &str) -> Result<Vec<GisFeature>> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let doc = XmlDoc::parse(xml).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid KML XML: {e}"),
    })?;
    let mut features = Vec::new();
    for pm in doc.descendants().filter(|n| n.has_tag_name("Placemark")) {
        let name = pm
            .children()
            .find(|c| c.has_tag_name("name"))
            .and_then(|c| c.text())
            .map(str::to_string);
        if let Some(coords_node) = pm.descendants().find(|d| d.has_tag_name("coordinates"))
            && let Some(text) = coords_node.text()
        {
            let pts: Vec<(f64, f64, Option<f64>)> = text
                .split_whitespace()
                .filter_map(|tup| {
                    let mut it = tup.split(',');
                    let lon = it.next()?.parse().ok()?;
                    let lat = it.next()?.parse().ok()?;
                    let ele = it.next().and_then(|s| s.parse().ok());
                    Some((lon, lat, ele))
                })
                .collect();
            if !pts.is_empty() {
                let is_line = pts.len() > 1
                    || pm
                        .descendants()
                        .any(|d| d.has_tag_name("LineString") || d.has_tag_name("Polygon"));
                features.push(GisFeature {
                    name,
                    coords: pts,
                    is_line,
                });
            }
        }
    }
    Ok(features)
}

fn write_geojson(features: &[GisFeature]) -> String {
    let feats: Vec<Value> = features
        .iter()
        .map(|f| {
            let props = match &f.name {
                Some(n) => json!({ "name": n }),
                None => json!({}),
            };
            let geom = if f.is_line {
                let cs: Vec<Value> = f
                    .coords
                    .iter()
                    .map(|&(lon, lat, ele)| match ele {
                        Some(e) => json!([lon, lat, e]),
                        None => json!([lon, lat]),
                    })
                    .collect();
                json!({ "type": "LineString", "coordinates": cs })
            } else {
                let (lon, lat, ele) = f.coords.first().copied().unwrap_or((0.0, 0.0, None));
                let c = match ele {
                    Some(e) => json!([lon, lat, e]),
                    None => json!([lon, lat]),
                };
                json!({ "type": "Point", "coordinates": c })
            };
            json!({ "type": "Feature", "properties": props, "geometry": geom })
        })
        .collect();
    serde_json::to_string_pretty(&json!({ "type": "FeatureCollection", "features": feats }))
        .unwrap_or_default()
}

fn write_gpx(features: &[GisFeature]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"AnyVerto\">\n",
    );
    for f in features {
        let name_tag = f
            .name
            .as_deref()
            .map(|n| format!("<name>{}</name>", escape_xml(n)))
            .unwrap_or_default();
        if f.is_line {
            out.push_str(&format!("  <trk>{name_tag}<trkseg>\n"));
            for &(lon, lat, ele) in &f.coords {
                let ele_tag = ele.map(|e| format!("<ele>{e}</ele>")).unwrap_or_default();
                out.push_str(&format!(
                    "    <trkpt lat=\"{lat}\" lon=\"{lon}\">{ele_tag}</trkpt>\n"
                ));
            }
            out.push_str("  </trkseg></trk>\n");
        } else if let Some(&(lon, lat, ele)) = f.coords.first() {
            let ele_tag = ele.map(|e| format!("<ele>{e}</ele>")).unwrap_or_default();
            out.push_str(&format!(
                "  <wpt lat=\"{lat}\" lon=\"{lon}\">{name_tag}{ele_tag}</wpt>\n"
            ));
        }
    }
    out.push_str("</gpx>\n");
    out
}

fn write_kml(features: &[GisFeature]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<kml xmlns=\"http://www.opengis.net/kml/2.2\"><Document>\n",
    );
    for f in features {
        let name_tag = f
            .name
            .as_deref()
            .map(|n| format!("<name>{}</name>", escape_xml(n)))
            .unwrap_or_default();
        let coord_str = f
            .coords
            .iter()
            .map(|&(lon, lat, ele)| format!("{lon},{lat},{}", ele.unwrap_or(0.0)))
            .collect::<Vec<_>>()
            .join(" ");
        let geom = if f.is_line {
            format!("<LineString><coordinates>{coord_str}</coordinates></LineString>")
        } else {
            format!("<Point><coordinates>{coord_str}</coordinates></Point>")
        };
        out.push_str(&format!("  <Placemark>{name_tag}{geom}</Placemark>\n"));
    }
    out.push_str("</Document></kml>\n");
    out
}

fn parse_shapefile(path: &Path, raw: &[u8]) -> Result<Vec<GisFeature>> {
    if raw.len() < 100 || u32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]) != 9994 {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid ESRI Shapefile header".to_string(),
        });
    }
    let mut features = Vec::new();
    let mut pos = 100usize;
    while let Some(content_words_u32) = read_u32_be(raw, pos + 4) {
        let content_words = content_words_u32 as usize;
        pos += 8;
        let rec_len = content_words.saturating_mul(2);
        if rec_len < 4 || pos.checked_add(rec_len).is_none_or(|end| end > raw.len()) {
            break;
        }
        let rec = &raw[pos..pos + rec_len];
        pos += rec_len;
        let Some(shape_type) = read_u32_le(rec, 0) else {
            continue;
        };
        match shape_type {
            1 | 11 | 21 if rec.len() >= 20 => {
                // Point / PointZ / PointM
                let (Some(x), Some(y)) = (read_f64_le(rec, 4), read_f64_le(rec, 12)) else {
                    continue;
                };
                let z = if shape_type == 11 {
                    read_f64_le(rec, 20)
                } else {
                    None
                };
                features.push(GisFeature {
                    name: None,
                    coords: vec![(x, y, z)],
                    is_line: false,
                });
            }
            3 | 5 | 13 | 15 | 23 | 25 if rec.len() >= 44 => {
                // PolyLine / Polygon variants
                let (Some(np), Some(npts)) = (read_u32_le(rec, 36), read_u32_le(rec, 40)) else {
                    continue;
                };
                let num_parts = np as usize;
                let num_points = npts as usize;
                let pts_start = 44 + num_parts.saturating_mul(4);
                if pts_start
                    .checked_add(num_points.saturating_mul(16))
                    .is_none_or(|end| end > rec.len())
                {
                    continue;
                }
                let mut part_starts = Vec::with_capacity(num_parts + 1);
                for p in 0..num_parts {
                    let o = 44 + p * 4;
                    if let Some(ps) = read_u32_le(rec, o) {
                        part_starts.push(ps as usize);
                    }
                }
                part_starts.push(num_points);
                for w in part_starts.windows(2) {
                    let mut coords = Vec::new();
                    for idx in w[0]..w[1].min(num_points) {
                        let o = pts_start + idx * 16;
                        if let (Some(x), Some(y)) = (read_f64_le(rec, o), read_f64_le(rec, o + 8)) {
                            coords.push((x, y, None));
                        }
                    }
                    if !coords.is_empty() {
                        features.push(GisFeature {
                            name: None,
                            coords,
                            is_line: true,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    Ok(features)
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// =========================================================================
// 3. Font Metadata Inspector & WOFF 1.0 Converter (ttf-parser + flate2)
// =========================================================================

pub struct FontConvertEngine;

impl FontConvertEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for FontConvertEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for FontConvertEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Ttf,
                target: FileFormat::Woff,
                semantic: OperationSemantic::Compress,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Wraps SFNT tables in WOFF 1.0 with zlib compression".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Otf,
                target: FileFormat::Woff,
                semantic: OperationSemantic::Compress,
                fidelity: ConversionFidelity::Lossless,
                notes: Some(
                    "Wraps OpenType/CFF tables in WOFF 1.0 with zlib compression".to_string(),
                ),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Woff,
                target: FileFormat::Ttf,
                semantic: OperationSemantic::Decompress,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Unwraps WOFF 1.0 SFNT tables to TTF".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Woff,
                target: FileFormat::Otf,
                semantic: OperationSemantic::Decompress,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Unwraps WOFF 1.0 SFNT tables to OTF".to_string()),
            },
        ];
        EngineDescriptor {
            id: "rust-font".to_string(),
            name: "Pure-Rust Font Engine (TTF / OTF <-> WOFF 1.0)".to_string(),
            version: "0.1.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: vec![FileFormat::Ttf, FileFormat::Otf, FileFormat::Woff],
                output_formats: vec![FileFormat::Woff, FileFormat::Ttf, FileFormat::Otf],
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Supports WOFF 1.0 only (WOFF2 Brotli glyph transforms not yet bundled). Respect font embedding licenses.".to_string(),
                ],
            }],
            limitations: vec!["100% pure Rust — zero fonttools/woff2 executables required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let raw = read_file_bounded(&job.source_path, DEFAULT_MAX_MEMORY_FILE_BYTES, "Font file")?;
        let out = match (job.source_format, job.target_format) {
            (FileFormat::Ttf | FileFormat::Otf, FileFormat::Woff) => {
                sfnt_to_woff(&job.source_path, &raw)?
            }
            (FileFormat::Woff, FileFormat::Ttf | FileFormat::Otf) => {
                woff_to_sfnt(&job.source_path, &raw)?
            }
            (from, to) => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: from.display_name().to_string(),
                    to: to.display_name().to_string(),
                    reason: "unsupported font conversion pair".to_string(),
                });
            }
        };
        fs::write(staging_path, out).map_err(|e| AnyvertError::io(staging_path, e))?;
        Ok(vec![ConversionWarning::info(
            "font_license_notice",
            "Ensure you have a license permitting webfont conversion/embedding.",
        )])
    }
}

/// Converts a TTF/OTF SFNT binary into a valid WOFF 1.0 webfont (zlib-compressed tables).
pub fn sfnt_to_woff(path: &Path, sfnt: &[u8]) -> Result<Vec<u8>> {
    if sfnt.len() < 12 {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid SFNT font header".to_string(),
        });
    }
    let flavor = &sfnt[0..4];
    let num_tables = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
    if sfnt.len() < 12 + num_tables * 16 {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "truncated SFNT table directory".to_string(),
        });
    }

    struct WoffTbl {
        tag: [u8; 4],
        orig_len: u32,
        checksum: u32,
        data: Vec<u8>,
    }
    let mut tables = Vec::with_capacity(num_tables);
    let mut total_sfnt_size = (12 + num_tables * 16) as u32;
    for i in 0..num_tables {
        let e = 12 + i * 16;
        let Some(tag_slice) = sfnt.get(e..e + 4) else {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "truncated SFNT table directory".to_string(),
            });
        };
        let tag: [u8; 4] = [tag_slice[0], tag_slice[1], tag_slice[2], tag_slice[3]];
        let checksum = read_u32_be(sfnt, e + 4).unwrap_or(0);
        let offset = read_u32_be(sfnt, e + 8).unwrap_or(0) as usize;
        let length = read_u32_be(sfnt, e + 12).unwrap_or(0) as usize;
        if offset
            .checked_add(length)
            .is_none_or(|end| end > sfnt.len())
        {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "SFNT table out of bounds".to_string(),
            });
        }
        let raw_tbl = &sfnt[offset..offset + length];
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(raw_tbl)
            .map_err(|err| AnyvertError::io(path, err))?;
        let compressed = enc.finish().map_err(|err| AnyvertError::io(path, err))?;
        let data = if compressed.len() < raw_tbl.len() {
            compressed
        } else {
            raw_tbl.to_vec()
        };
        total_sfnt_size = total_sfnt_size.saturating_add((length as u32).next_multiple_of(4));
        tables.push(WoffTbl {
            tag,
            orig_len: length as u32,
            checksum,
            data,
        });
    }

    let mut body = Vec::new();
    let mut dir = Vec::with_capacity(num_tables * 20);
    let data_start = 44 + num_tables * 20;
    for t in &tables {
        let offset = (data_start + body.len()) as u32;
        dir.extend_from_slice(&t.tag);
        dir.extend_from_slice(&offset.to_be_bytes());
        dir.extend_from_slice(&(t.data.len() as u32).to_be_bytes());
        dir.extend_from_slice(&t.orig_len.to_be_bytes());
        dir.extend_from_slice(&t.checksum.to_be_bytes());
        body.extend_from_slice(&t.data);
        while !body.len().is_multiple_of(4) {
            body.push(0);
        }
    }

    let total_len = (data_start + body.len()) as u32;
    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(b"wOFF");
    out.extend_from_slice(flavor);
    out.extend_from_slice(&total_len.to_be_bytes());
    out.extend_from_slice(&(num_tables as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&total_sfnt_size.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // majorVersion
    out.extend_from_slice(&0u16.to_be_bytes()); // minorVersion
    out.extend_from_slice(&[0u8; 20]); // metaOffset/Len/OrigLen, privOffset/Len
    out.extend_from_slice(&dir);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Converts a WOFF 1.0 webfont back into an SFNT (TTF/OTF) font binary.
pub fn woff_to_sfnt(path: &Path, woff: &[u8]) -> Result<Vec<u8>> {
    if woff.len() < 44 || &woff[0..4] != b"wOFF" {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "invalid WOFF 1.0 header".to_string(),
        });
    }
    let flavor = &woff[4..8];
    let num_tables = u16::from_be_bytes([woff[12], woff[13]]) as usize;
    if woff.len() < 44 + num_tables * 20 {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "truncated WOFF table directory".to_string(),
        });
    }

    let mut body = Vec::new();
    let mut dir = Vec::with_capacity(num_tables * 16);
    let data_start = 12 + num_tables * 16;
    for i in 0..num_tables {
        let e = 44 + i * 20;
        let Some(tag) = woff.get(e..e + 4) else {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "truncated WOFF table directory".to_string(),
            });
        };
        let offset = read_u32_be(woff, e + 4).unwrap_or(0) as usize;
        let comp_len = read_u32_be(woff, e + 8).unwrap_or(0) as usize;
        let orig_len = read_u32_be(woff, e + 12).unwrap_or(0) as usize;
        let Some(checksum) = woff.get(e + 16..e + 20) else {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "truncated WOFF table directory".to_string(),
            });
        };
        if offset
            .checked_add(comp_len)
            .is_none_or(|end| end > woff.len())
        {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "WOFF table out of bounds".to_string(),
            });
        }
        let slice = &woff[offset..offset + comp_len];
        let decoded = if comp_len < orig_len {
            let mut dec = ZlibDecoder::new(slice);
            let mut buf = Vec::with_capacity(orig_len);
            dec.read_to_end(&mut buf)
                .map_err(|err| AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: format!("WOFF zlib inflate failed: {err}"),
                })?;
            buf
        } else {
            slice.to_vec()
        };
        let out_off = (data_start + body.len()) as u32;
        dir.extend_from_slice(tag);
        dir.extend_from_slice(checksum);
        dir.extend_from_slice(&out_off.to_be_bytes());
        dir.extend_from_slice(&(decoded.len() as u32).to_be_bytes());
        body.extend_from_slice(&decoded);
        while !body.len().is_multiple_of(4) {
            body.push(0);
        }
    }

    let max_pow2 = (num_tables as u16).next_power_of_two() / 2;
    let search_range = max_pow2 * 16;
    let entry_selector = if max_pow2 > 0 {
        max_pow2.trailing_zeros() as u16
    } else {
        0
    };
    let range_shift = (num_tables as u16)
        .saturating_mul(16)
        .saturating_sub(search_range);

    let mut out = Vec::with_capacity(data_start + body.len());
    out.extend_from_slice(flavor);
    out.extend_from_slice(&(num_tables as u16).to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    out.extend_from_slice(&dir);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Unpacks individual font faces from a TrueType/OpenType Collection (`.ttc`/`.otc`).
pub fn unpack_ttc_faces(ttc_path: &Path, output_dir: &Path) -> Result<Vec<PathBuf>> {
    let data = read_file_bounded(ttc_path, DEFAULT_MAX_MEMORY_FILE_BYTES, "Font collection")?;
    if data.len() < 12 || &data[0..4] != b"ttcf" {
        return Err(AnyvertError::ImageError {
            path: ttc_path.to_path_buf(),
            message: "not a valid TTC/OTC collection".to_string(),
        });
    }
    let count = read_u32_be(&data, 8).unwrap_or(0) as usize;
    let max_possible_faces = data.len().saturating_sub(12) / 4;
    let count = count.min(max_possible_faces);
    fs::create_dir_all(to_extended_length_path(output_dir))
        .map_err(|e| AnyvertError::io(output_dir, e))?;
    let stem = anyvert_core::sanitize_filename_stem(
        &ttc_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "font".to_string()),
    );
    let mut outputs = Vec::with_capacity(count);
    for i in 0..count {
        let off_pos = 12 + i * 4;
        let Some(f_off) = read_u32_be(&data, off_pos).map(|v| v as usize) else {
            break;
        };
        if f_off + 12 > data.len() {
            continue;
        }
        let is_otf = &data[f_off..f_off + 4] == b"OTTO";
        let num_tables = u16::from_be_bytes([data[f_off + 4], data[f_off + 5]]) as usize;
        if f_off + 12 + num_tables * 16 > data.len() {
            continue;
        }
        let mut dir = Vec::with_capacity(num_tables * 16);
        let mut body = Vec::new();
        let data_start = 12 + num_tables * 16;
        for t in 0..num_tables {
            let e = f_off + 12 + t * 16;
            let tag = &data[e..e + 4];
            let checksum = &data[e + 4..e + 8];
            let (Some(tbl_off_u), Some(tbl_len_u)) =
                (read_u32_be(&data, e + 8), read_u32_be(&data, e + 12))
            else {
                continue;
            };
            let tbl_off = tbl_off_u as usize;
            let tbl_len = tbl_len_u as usize;
            if tbl_off
                .checked_add(tbl_len)
                .is_none_or(|end| end > data.len())
            {
                continue;
            }
            let new_off = (data_start + body.len()) as u32;
            dir.extend_from_slice(tag);
            dir.extend_from_slice(checksum);
            dir.extend_from_slice(&new_off.to_be_bytes());
            dir.extend_from_slice(&(tbl_len as u32).to_be_bytes());
            body.extend_from_slice(&data[tbl_off..tbl_off + tbl_len]);
            while !body.len().is_multiple_of(4) {
                body.push(0);
            }
        }
        let mut font = Vec::with_capacity(data_start + body.len());
        font.extend_from_slice(&data[f_off..f_off + 12]);
        font.extend_from_slice(&dir);
        font.extend_from_slice(&body);
        let ext = if is_otf { "otf" } else { "ttf" };
        let out_path = output_dir.join(format!("{stem}_face_{i}.{ext}"));
        fs::write(&out_path, &font).map_err(|e| AnyvertError::io(&out_path, e))?;
        outputs.push(out_path);
    }
    Ok(outputs)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontInfo {
    pub face_count: u32,
    pub family: Option<String>,
    pub subfamily: Option<String>,
    pub full_name: Option<String>,
    pub postscript_name: Option<String>,
    pub version: Option<String>,
    pub copyright: Option<String>,
    pub glyph_count: u16,
    pub units_per_em: u16,
    pub is_variable: bool,
    pub tables: Vec<String>,
}

/// Inspects TrueType, OpenType, and Font Collection metadata without modifying the font.
pub fn inspect_font(path: &Path) -> Result<FontInfo> {
    let data = read_file_bounded(path, DEFAULT_MAX_MEMORY_FILE_BYTES, "Font file")?;
    // Pre-validate SFNT table bounds so malformed offset+length fields never trigger `ttf-parser` overflow assertions.
    let check_sfnt = |base: usize| -> Result<()> {
        if base + 12 > data.len() {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "truncated SFNT header".to_string(),
            });
        }
        let num_tables = u16::from_be_bytes([data[base + 4], data[base + 5]]) as usize;
        let dir_end = base
            .checked_add(12)
            .and_then(|v| v.checked_add(num_tables.saturating_mul(16)))
            .ok_or_else(|| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "SFNT directory overflow".to_string(),
            })?;
        if dir_end > data.len() {
            return Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "truncated SFNT table directory".to_string(),
            });
        }
        for i in 0..num_tables {
            let e = base + 12 + i * 16;
            let (Some(off), Some(len)) = (read_u32_be(&data, e + 8), read_u32_be(&data, e + 12))
            else {
                return Err(AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: "corrupt SFNT table record".to_string(),
                });
            };
            if (off as u64)
                .checked_add(len as u64)
                .is_none_or(|end| end > data.len() as u64)
            {
                return Err(AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: "SFNT table offset/length exceeds file size".to_string(),
                });
            }
        }
        Ok(())
    };
    if data.len() >= 12 && &data[0..4] == b"ttcf" {
        let first_off = read_u32_be(&data, 12).unwrap_or(0) as usize;
        check_sfnt(first_off)?;
    } else if data.len() >= 12 {
        check_sfnt(0)?;
    }
    let path_owned = path.to_path_buf();
    let parsed =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || -> Result<FontInfo> {
            let face_count = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
            let face = ttf_parser::Face::parse(&data, 0).map_err(|e| AnyvertError::ImageError {
                path: path_owned.clone(),
                message: format!("invalid font file: {e}"),
            })?;

            let read_name = |id: u16| -> Option<String> {
                face.names()
                    .into_iter()
                    .find(|n| n.name_id == id && n.is_unicode())
                    .and_then(|n| n.to_string())
            };

            let mut tables = Vec::new();
            for tag in [
                "head", "hhea", "maxp", "OS/2", "hmtx", "cmap", "loca", "glyf", "CFF ", "CFF2",
                "name", "post", "GDEF", "GPOS", "GSUB", "fvar", "COLR", "CPAL",
            ] {
                let mut b = [0u8; 4];
                b.copy_from_slice(tag.as_bytes());
                if face
                    .raw_face()
                    .table(ttf_parser::Tag::from_bytes(&b))
                    .is_some()
                {
                    tables.push(tag.trim().to_string());
                }
            }

            Ok(FontInfo {
                face_count,
                family: read_name(ttf_parser::name_id::FAMILY),
                subfamily: read_name(ttf_parser::name_id::SUBFAMILY),
                full_name: read_name(ttf_parser::name_id::FULL_NAME),
                postscript_name: read_name(ttf_parser::name_id::POST_SCRIPT_NAME),
                version: read_name(ttf_parser::name_id::VERSION),
                copyright: read_name(ttf_parser::name_id::COPYRIGHT_NOTICE),
                glyph_count: face.number_of_glyphs(),
                units_per_em: face.units_per_em(),
                is_variable: face.is_variable(),
                tables,
            })
        }));
    match parsed {
        Ok(res) => res,
        Err(_) => Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "corrupt or malformed font tables".to_string(),
        }),
    }
}

fn read_u32_le(slice: &[u8], off: usize) -> Option<u32> {
    let b = slice.get(off..off.checked_add(4)?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn read_u32_be(slice: &[u8], off: usize) -> Option<u32> {
    let b = slice.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn read_f32_le(slice: &[u8], off: usize) -> Option<f32> {
    let b = slice.get(off..off.checked_add(4)?)?;
    Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn read_f64_le(slice: &[u8], off: usize) -> Option<f64> {
    let b = slice.get(off..off.checked_add(8)?)?;
    Some(f64::from_le_bytes([
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_stl_obj_and_off_meshes() {
        let dir = tempfile::tempdir().unwrap();
        let mesh = TriangleMesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
        };
        let stl = dir.path().join("tri.stl");
        fs::write(&stl, write_stl_binary(&mesh)).unwrap();
        let parsed_stl = parse_stl(&stl, &fs::read(&stl).unwrap()).unwrap();
        assert_eq!(parsed_stl.triangles.len(), 1);

        let obj_text = write_obj(&parsed_stl);
        let parsed_obj = parse_obj(&obj_text);
        assert_eq!(parsed_obj.vertices.len(), 3);
        assert_eq!(parsed_obj.triangles.len(), 1);

        let off_text = write_off(&parsed_obj);
        let parsed_off = parse_off(Path::new("tri.off"), &off_text).unwrap();
        assert_eq!(parsed_off.vertices.len(), 3);
        assert_eq!(parsed_off.triangles.len(), 1);
    }

    #[test]
    fn round_trips_geojson_gpx_and_kml() {
        let features = vec![
            GisFeature {
                name: Some("Origin".to_string()),
                coords: vec![(77.5946, 12.9716, Some(920.0))],
                is_line: false,
            },
            GisFeature {
                name: Some("Route".to_string()),
                coords: vec![(77.59, 12.97, None), (77.60, 12.98, None)],
                is_line: true,
            },
        ];
        let gj = write_geojson(&features);
        let f1 = parse_geojson(Path::new("a.geojson"), &gj).unwrap();
        assert_eq!(f1.len(), 2);

        let gpx = write_gpx(&f1);
        let f2 = parse_gpx(Path::new("a.gpx"), &gpx).unwrap();
        assert_eq!(f2.len(), 2);

        let kml = write_kml(&f2);
        let f3 = parse_kml(Path::new("a.kml"), &kml).unwrap();
        assert_eq!(f3.len(), 2);
    }

    #[test]
    fn round_trips_ply_gltf_glb_and_3mf_meshes() {
        let dir = tempfile::tempdir().unwrap();
        let mesh = TriangleMesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
        };

        let ply = write_ply_ascii(&mesh);
        let mp = parse_ply(Path::new("tri.ply"), ply.as_bytes()).unwrap();
        assert_eq!(mp.triangles.len(), 1);

        let gltf = write_gltf_embedded(&mesh);
        let mg = parse_gltf_json(Path::new("tri.gltf"), &gltf).unwrap();
        assert_eq!(mg.vertices.len(), 3);
        assert_eq!(mg.triangles.len(), 1);

        let glb = write_glb(&mesh);
        let mb = parse_glb(Path::new("tri.glb"), &glb).unwrap();
        assert_eq!(mb.vertices.len(), 3);
        assert_eq!(mb.triangles.len(), 1);

        let mf = dir.path().join("tri.3mf");
        write_3mf(&mesh, &mf).unwrap();
        let m3 = parse_3mf(&mf).unwrap();
        assert_eq!(m3.triangles.len(), 1);
    }

    #[test]
    fn parses_esri_shapefile_point_geometry() {
        let mut shp = vec![0u8; 100];
        shp[0..4].copy_from_slice(&9994u32.to_be_bytes());
        // Record header (8 bytes) + Point content (20 bytes = 10 16-bit words)
        shp.extend_from_slice(&1u32.to_be_bytes());
        shp.extend_from_slice(&10u32.to_be_bytes());
        shp.extend_from_slice(&1u32.to_le_bytes()); // Point
        shp.extend_from_slice(&77.59f64.to_le_bytes());
        shp.extend_from_slice(&12.97f64.to_le_bytes());
        let feats = parse_shapefile(Path::new("pts.shp"), &shp).unwrap();
        assert_eq!(feats.len(), 1);
        assert!(!feats[0].is_line);
        assert!((feats[0].coords[0].0 - 77.59).abs() < 1e-6);
    }

    #[test]
    fn round_trips_minimal_sfnt_woff1() {
        let mut sfnt = vec![0u8; 12 + 16];
        sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        sfnt[4..6].copy_from_slice(&1u16.to_be_bytes());
        sfnt[12..16].copy_from_slice(b"test");
        sfnt[20..24].copy_from_slice(&28u32.to_be_bytes());
        sfnt[24..28].copy_from_slice(&16u32.to_be_bytes());
        sfnt.extend_from_slice(&[0x42u8; 16]);

        let woff = sfnt_to_woff(Path::new("a.ttf"), &sfnt).unwrap();
        assert!(woff.starts_with(b"wOFF"));
        let back = woff_to_sfnt(Path::new("a.woff"), &woff).unwrap();
        assert_eq!(&back[0..4], &[0x00, 0x01, 0x00, 0x00]);
        assert!((back[28..44]).iter().all(|&b| b == 0x42));
    }

    #[test]
    fn rejects_malformed_gltf_bounds_and_huge_counts_without_panicking() {
        let bad_acc = r#"{
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 99}, "indices": 42}]}],
            "accessors": [],
            "bufferViews": [],
            "buffers": []
        }"#;
        assert!(parse_gltf_json(Path::new("bad.gltf"), bad_acc).is_err());

        let huge_count = r#"{
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
            "accessors": [{"bufferView": 0, "count": 9999999999, "componentType": 5126}],
            "bufferViews": [{"buffer": 0, "byteOffset": 0}],
            "buffers": [{"uri": "data:application/octet-stream;base64,AAAAAAAAAAAAAAAA"}]
        }"#;
        let mesh = parse_gltf_json(Path::new("huge.gltf"), huge_count).unwrap();
        assert_eq!(mesh.vertices.len(), 1);
    }
}

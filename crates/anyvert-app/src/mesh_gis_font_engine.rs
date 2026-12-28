use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, EngineCapability, EngineDescriptor, FileFormat, Operation,
    OperationSemantic, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use roxmltree::Document as XmlDoc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

// =========================================================================
// 1. 3D Triangle Mesh Engine (STL ASCII/Binary <-> OBJ <-> OFF)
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
        let fmts = [FileFormat::Stl, FileFormat::Obj, FileFormat::Off];
        let mut edges = Vec::new();
        for &src in &fmts {
            for &dst in &fmts {
                edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::GeometryConvert,
                    fidelity: if src == FileFormat::Obj && dst != FileFormat::Obj {
                        ConversionFidelity::WithLimitations
                    } else {
                        ConversionFidelity::Lossless
                    },
                    notes: Some(if dst == FileFormat::Stl {
                        "Exports binary STL triangle mesh (no materials/UVs)".to_string()
                    } else {
                        "Pure-Rust triangle mesh conversion".to_string()
                    }),
                });
            }
        }
        EngineDescriptor {
            id: "rust-mesh3d".to_string(),
            name: "Pure-Rust 3D Mesh Engine (STL / OBJ / OFF)".to_string(),
            version: "0.1.0".to_string(),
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
                    "Preserves geometry/triangles; OBJ materials (.mtl), UVs, and textures are not preserved."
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
        let raw = fs::read(to_extended_length_path(&job.source_path))
            .map_err(|e| AnyvertError::io(&job.source_path, e))?;
        let mesh = match job.source_format {
            FileFormat::Stl => parse_stl(&job.source_path, &raw)?,
            FileFormat::Obj => parse_obj(&String::from_utf8_lossy(&raw)),
            FileFormat::Off => parse_off(&job.source_path, &String::from_utf8_lossy(&raw))?,
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: other.display_name().to_string(),
                    to: job.target_format.display_name().to_string(),
                    reason: "unsupported 3D input".to_string(),
                });
            }
        };

        let mut warnings = Vec::new();
        if job.source_format == FileFormat::Obj && job.target_format != FileFormat::Obj {
            warnings.push(ConversionWarning::info(
                "mesh_geometry_only",
                "Only triangle geometry is exported; OBJ materials, normals, and UVs are dropped.",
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

pub fn inspect_mesh(path: &Path, fmt: FileFormat) -> Result<MeshInfo> {
    let raw = fs::read(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mesh = match fmt {
        FileFormat::Stl => parse_stl(path, &raw)?,
        FileFormat::Obj => parse_obj(&String::from_utf8_lossy(&raw)),
        FileFormat::Off => parse_off(path, &String::from_utf8_lossy(&raw))?,
        other => {
            return Err(AnyvertError::InvalidOption {
                name: "format".to_string(),
                reason: format!("mesh inspect unsupported for {}", other.display_name()),
            });
        }
    };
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
    let mut vertices = Vec::with_capacity(nv);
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
    header[..20].copy_from_slice(b"AnyVert Binary STL  ");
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
    let mut out = String::from("# Exported by AnyVert\n");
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
        let fmts = [
            FileFormat::GeoJson,
            FileFormat::Gpx,
            FileFormat::Kml,
            FileFormat::Kmz,
        ];
        let mut edges = Vec::new();
        for &src in &fmts {
            for &dst in &fmts {
                edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::GeospatialConvert,
                    fidelity: ConversionFidelity::WithLimitations,
                    notes: Some("WGS84 (EPSG:4326) points & linestrings/tracks".to_string()),
                });
            }
        }
        EngineDescriptor {
            id: "rust-gis".to_string(),
            name: "Pure-Rust GIS Vector Engine (GeoJSON / GPX / KML / KMZ)".to_string(),
            version: "0.1.0".to_string(),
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
                    "Assumes WGS84 (EPSG:4326) lon/lat coordinates; polygons flatten to outer ring."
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
        Ok(vec![ConversionWarning::info(
            "crs_wgs84",
            "Coordinates preserved in WGS84 (EPSG:4326).",
        )])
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
    let ext = to_extended_length_path(path);
    match fmt {
        FileFormat::GeoJson => {
            let txt = fs::read_to_string(&ext).map_err(|e| AnyvertError::io(path, e))?;
            parse_geojson(path, &txt)
        }
        FileFormat::Gpx => {
            let txt = fs::read_to_string(&ext).map_err(|e| AnyvertError::io(path, e))?;
            parse_gpx(path, &txt)
        }
        FileFormat::Kml => {
            let txt = fs::read_to_string(&ext).map_err(|e| AnyvertError::io(path, e))?;
            parse_kml(path, &txt)
        }
        FileFormat::Kmz => {
            let file = File::open(&ext).map_err(|e| AnyvertError::io(path, e))?;
            let mut zip = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: format!("invalid KMZ archive: {e}"),
            })?;
            for i in 0..zip.len() {
                if let Ok(mut entry) = zip.by_index(i)
                    && entry
                        .name()
                        .is_ok_and(|n| n.to_ascii_lowercase().ends_with(".kml"))
                {
                    let mut kml = String::new();
                    entry
                        .read_to_string(&mut kml)
                        .map_err(|e| AnyvertError::io(path, e))?;
                    return parse_kml(path, &kml);
                }
            }
            Err(AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: "KMZ archive contains no .kml document".to_string(),
            })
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
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"AnyVert\">\n",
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

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// =========================================================================
// 3. Font Metadata Inspector (TTF / OTF / TTC via ttf-parser)
// =========================================================================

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
    let data = fs::read(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let face_count = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
    let face = ttf_parser::Face::parse(&data, 0).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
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
        "head", "hhea", "maxp", "OS/2", "hmtx", "cmap", "loca", "glyf", "CFF ", "CFF2", "name",
        "post", "GDEF", "GPOS", "GSUB", "fvar", "COLR", "CPAL",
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
}

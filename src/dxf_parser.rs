use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::Path;

use dxf::Drawing;
use dxf::entities::EntityType;

use crate::schema::{ColumnNode, GridAxes, MaterialSpec, Plot, ProjectSpec, Setbacks, Storey};

const GRID_LAYER: &str = "STR_GRID";
const COLUMN_LAYER: &str = "STR_COL";
const BEAM_LAYER: &str = "STR_BEAM";
const EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DxfParseError {
    message: String,
}

impl DxfParseError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for DxfParseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for DxfParseError {}

/// Parse a 2D structural DXF layout into the shared engineering JSON model.
pub fn parse_dxf_layout(
    path: &Path,
    storeys: Vec<Storey>,
    material: MaterialSpec,
) -> Result<ProjectSpec, DxfParseError> {
    if storeys.is_empty() {
        return Err(DxfParseError::new("storeys are required"));
    }
    if material.concrete_grade.trim().is_empty() || material.reinforcement_grade.trim().is_empty() {
        return Err(DxfParseError::new(
            "material concrete_grade and reinforcement_grade are required",
        ));
    }

    let text = fs::read_to_string(path).map_err(|error| {
        DxfParseError::new(format!("failed to read DXF '{}': {error}", path.display()))
    })?;
    let coordinate_scale = dxf_coordinate_scale(&text)
        .map_err(|message| DxfParseError::new(format!("DXF '{}': {message}", path.display())))?;

    let drawing = Drawing::load_file(path).map_err(|error| {
        DxfParseError::new(format!("failed to read DXF '{}': {error}", path.display()))
    })?;

    let mut has_grid = false;
    let mut has_columns = false;
    let mut has_beams = false;
    let mut x_coordinates = Vec::new();
    let mut y_coordinates = Vec::new();
    let mut columns = Vec::new();
    let mut beam_lengths_m = Vec::new();

    for entity in drawing.entities() {
        match &entity.specific {
            EntityType::Line(line) if entity.common.layer == GRID_LAYER => {
                has_grid = true;
                let p1_x = line.p1.x * coordinate_scale;
                let p1_y = line.p1.y * coordinate_scale;
                let p2_x = line.p2.x * coordinate_scale;
                let p2_y = line.p2.y * coordinate_scale;
                let dx = (p2_x - p1_x).abs();
                let dy = (p2_y - p1_y).abs();

                if dx <= EPSILON {
                    push_unique(&mut x_coordinates, (p1_x + p2_x) / 2.0);
                } else if dy <= EPSILON {
                    push_unique(&mut y_coordinates, (p1_y + p2_y) / 2.0);
                }
            }
            EntityType::LwPolyline(polyline) if entity.common.layer == GRID_LAYER => {
                has_grid = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices
                    .iter()
                    .map(|vertex| (vertex.x * coordinate_scale, vertex.y * coordinate_scale))
                    .collect();
                collect_polyline_grid_axes(&vertices, &mut x_coordinates, &mut y_coordinates);
            }
            EntityType::Polyline(polyline) if entity.common.layer == GRID_LAYER => {
                has_grid = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices()
                    .map(|vertex| {
                        (
                            vertex.location.x * coordinate_scale,
                            vertex.location.y * coordinate_scale,
                        )
                    })
                    .collect();
                collect_polyline_grid_axes(&vertices, &mut x_coordinates, &mut y_coordinates);
            }
            EntityType::LwPolyline(polyline) if entity.common.layer == COLUMN_LAYER => {
                has_columns = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices
                    .iter()
                    .map(|vertex| (vertex.x * coordinate_scale, vertex.y * coordinate_scale))
                    .collect();
                if let Some(column) = column_from_points(&vertices, columns.len()) {
                    columns.push(column);
                }
            }
            EntityType::Polyline(polyline) if entity.common.layer == COLUMN_LAYER => {
                has_columns = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices()
                    .map(|vertex| {
                        (
                            vertex.location.x * coordinate_scale,
                            vertex.location.y * coordinate_scale,
                        )
                    })
                    .collect();
                if let Some(column) = column_from_points(&vertices, columns.len()) {
                    columns.push(column);
                }
            }
            EntityType::Line(line) if entity.common.layer == BEAM_LAYER => {
                has_beams = true;
                let length =
                    ((line.p2.x - line.p1.x).hypot(line.p2.y - line.p1.y)) * coordinate_scale;
                if length > EPSILON {
                    beam_lengths_m.push(length);
                }
            }
            EntityType::LwPolyline(polyline) if entity.common.layer == BEAM_LAYER => {
                has_beams = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices
                    .iter()
                    .map(|vertex| (vertex.x * coordinate_scale, vertex.y * coordinate_scale))
                    .collect();
                if let Some(length) = polyline_segment_length(&vertices, polyline.is_closed()) {
                    beam_lengths_m.push(length);
                }
            }
            EntityType::Polyline(polyline) if entity.common.layer == BEAM_LAYER => {
                has_beams = true;
                let vertices: Vec<(f64, f64)> = polyline
                    .vertices()
                    .map(|vertex| {
                        (
                            vertex.location.x * coordinate_scale,
                            vertex.location.y * coordinate_scale,
                        )
                    })
                    .collect();
                if let Some(length) = polyline_segment_length(&vertices, polyline.is_closed()) {
                    beam_lengths_m.push(length);
                }
            }
            _ => {}
        }
    }

    let missing = [
        (GRID_LAYER, has_grid),
        (COLUMN_LAYER, has_columns),
        (BEAM_LAYER, has_beams),
    ]
    .iter()
    .filter_map(|(name, present)| if !present { Some(*name) } else { None })
    .collect::<Vec<_>>();

    if !missing.is_empty() {
        return Err(DxfParseError::new(format!(
            "DXF '{}' is missing required structural layer{}: {}",
            path.display(),
            if missing.len() == 1 { "" } else { "s" },
            missing.join(", ")
        )));
    }

    if x_coordinates.is_empty() || y_coordinates.is_empty() {
        return Err(DxfParseError::new(format!(
            "DXF '{}' has no parseable horizontal or vertical lines on {GRID_LAYER}",
            path.display()
        )));
    }

    if columns.is_empty() {
        return Err(DxfParseError::new(format!(
            "DXF '{}' has no parseable column polylines on {COLUMN_LAYER}",
            path.display()
        )));
    }

    x_coordinates.sort_by(|left, right| left.total_cmp(right));
    y_coordinates.sort_by(|left, right| left.total_cmp(right));
    let project_name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Structural DXF project")
        .to_string();

    let (length_m, width_m) =
        drawing_plot_dimensions(&drawing, &x_coordinates, &y_coordinates, coordinate_scale);

    Ok(ProjectSpec {
        project_name,
        plot: Plot { length_m, width_m },
        setbacks: Setbacks {
            front_m: 0.0,
            rear_m: 0.0,
            side_m: 0.0,
        },
        grid_axes: GridAxes {
            x_m: x_coordinates,
            y_m: y_coordinates,
        },
        columns,
        beam_lengths_m,
        storeys,
        material,
        boq_summary: None,
    })
}

fn collect_polyline_grid_axes(
    vertices: &[(f64, f64)],
    x_coordinates: &mut Vec<f64>,
    y_coordinates: &mut Vec<f64>,
) {
    if vertices.len() < 2 {
        return;
    }

    for segment in 0..vertices.len() {
        let start = vertices[segment];
        let end = vertices[(segment + 1) % vertices.len()];
        let dx = (end.0 - start.0).abs();
        let dy = (end.1 - start.1).abs();

        if dx <= EPSILON {
            push_unique(x_coordinates, (start.0 + end.0) / 2.0);
        } else if dy <= EPSILON {
            push_unique(y_coordinates, (start.1 + end.1) / 2.0);
        }
    }
}

fn column_from_points(points: &[(f64, f64)], index: usize) -> Option<ColumnNode> {
    if points.len() < 2 {
        return None;
    }

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for &(x, y) in points {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }

    let width_m = max_x - min_x;
    let depth_m = max_y - min_y;
    if !width_m.is_finite() || !depth_m.is_finite() || width_m <= EPSILON || depth_m <= EPSILON {
        return None;
    }

    Some(ColumnNode {
        id: format!("C{}", index + 1),
        x_m: (min_x + max_x) / 2.0,
        y_m: (min_y + max_y) / 2.0,
        width_m,
        depth_m,
        rotation_deg: 0.0,
    })
}

fn push_unique(values: &mut Vec<f64>, value: f64) {
    if value.is_finite()
        && !values
            .iter()
            .any(|existing| (existing - value).abs() <= EPSILON)
    {
        values.push(value);
    }
}

fn dxf_coordinate_scale(text: &str) -> Result<f64, String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let insunits_index = lines.iter().position(|line| *line == "$INSUNITS");
    let Some(index) = insunits_index else {
        return Err(
            "missing $INSUNITS header variable; unitless DXF files are unsupported".to_string(),
        );
    };
    if index + 2 >= lines.len() {
        return Err("missing $INSUNITS value".to_string());
    }

    let code = lines[index + 1].parse::<i32>();
    let value = lines[index + 2].parse::<i32>();
    if code != Ok(70) || value.is_err() {
        return Err("invalid $INSUNITS header variable".to_string());
    }

    match value.expect("value was parsed") {
        6 => Ok(1.0),
        4 => Ok(0.001),
        0 => Err("unitless DXF ($INSUNITS = 0) is unsupported".to_string()),
        code => Err(format!("unsupported $INSUNITS code {code}")),
    }
}

fn polyline_segment_length(vertices: &[(f64, f64)], closed: bool) -> Option<f64> {
    if vertices.len() < 2 {
        return None;
    }
    let mut length = 0.0;
    for segment in 0..vertices.len() - 1 {
        let start = vertices[segment];
        let end = vertices[segment + 1];
        length += (end.0 - start.0).hypot(end.1 - start.1);
    }
    if closed {
        let start = vertices[vertices.len() - 1];
        let end = vertices[0];
        length += (end.0 - start.0).hypot(end.1 - start.1);
    }
    (length > EPSILON).then_some(length)
}

fn drawing_plot_dimensions(
    drawing: &Drawing,
    x_coordinates: &[f64],
    y_coordinates: &[f64],
    coordinate_scale: f64,
) -> (f64, f64) {
    let header_length =
        (drawing.header.maximum_drawing_extents.x - drawing.header.minimum_drawing_extents.x).abs()
            * coordinate_scale;
    let header_width =
        (drawing.header.maximum_drawing_extents.y - drawing.header.minimum_drawing_extents.y).abs()
            * coordinate_scale;

    if header_length > EPSILON && header_width > EPSILON {
        return (header_length, header_width);
    }

    let length_m = x_coordinates
        .first()
        .zip(x_coordinates.last())
        .map(|(minimum, maximum)| (maximum - minimum).abs())
        .unwrap_or(0.0);
    let width_m = y_coordinates
        .first()
        .zip(y_coordinates.last())
        .map(|(minimum, maximum)| (maximum - minimum).abs())
        .unwrap_or(0.0);
    (length_m, width_m)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::parse_dxf_layout;
    use crate::schema::{MaterialSpec, Storey};

    fn explicit_inputs() -> (Vec<Storey>, MaterialSpec) {
        (
            vec![Storey {
                name: "GF".to_string(),
                elevation_m: 0.0,
                height_m: 3.2,
            }],
            MaterialSpec {
                concrete_grade: "M25".to_string(),
                reinforcement_grade: "Fe500D".to_string(),
            },
        )
    }

    fn fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name)
    }

    fn temporary_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("aec-core-{name}-{unique}.dxf"))
    }

    #[test]
    fn parses_g3_villa_layout() {
        let (storeys, material) = explicit_inputs();
        let spec = parse_dxf_layout(&fixture_path("g3_villa_template.dxf"), storeys, material)
            .expect("G+3 villa fixture should parse");

        assert_eq!(spec.project_name, "g3_villa_template");
        assert_eq!(spec.plot.length_m, 18.0);
        assert_eq!(spec.plot.width_m, 12.0);
        assert_eq!(spec.grid_axes.x_m, vec![0.0, 3.0, 6.0, 9.0]);
        assert_eq!(spec.grid_axes.y_m, vec![0.0, 4.0, 8.0, 13.0]);
        assert_eq!(spec.columns.len(), 12);
        assert_eq!(spec.columns[0].id, "C1");
        assert_eq!(spec.columns[0].x_m, 0.15);
        assert_eq!(spec.columns[0].y_m, 0.225);
        assert_eq!(spec.columns[0].width_m, 0.3);
        assert_eq!(spec.columns[0].depth_m, 0.45);
        assert_eq!(spec.beam_lengths_m, vec![9.0]);
        assert_eq!(spec.storeys.len(), 1);
        assert_eq!(spec.material.concrete_grade, "M25");
    }

    #[test]
    fn preserves_repeated_beam_lengths() {
        let fixture = fs::read_to_string(fixture_path("g3_villa_template.dxf"))
            .expect("fixture should be readable");
        let beam_entity = "0\nLINE\n8\nSTR_BEAM\n10\n0.0\n20\n0.0\n11\n9.0\n21\n0.0\n";
        let path = temporary_path("repeated-beams");
        fs::write(
            &path,
            fixture.replace(beam_entity, &format!("{beam_entity}{beam_entity}")),
        )
        .expect("fixture with repeated beam should be written");

        let (storeys, material) = explicit_inputs();
        let spec = parse_dxf_layout(&path, storeys, material)
            .expect("fixture with repeated beam should parse");
        fs::remove_file(path).expect("temporary fixture should be removed");

        assert_eq!(spec.beam_lengths_m, vec![9.0, 9.0]);
    }

    #[test]
    fn missing_required_layer_returns_clean_error() {
        let path = temporary_path("missing-layer");
        fs::write(
            &path,
            r#"0
SECTION
2
HEADER
9
$INSUNITS
70
6
0
ENDSEC
0
SECTION
2
ENTITIES
0
LINE
8
STR_GRID
10
0
20
0
11
9
21
0
0
ENDSEC
0
EOF
"#,
        )
        .expect("temporary fixture should be written");

        let (storeys, material) = explicit_inputs();
        let error = parse_dxf_layout(&path, storeys, material)
            .expect_err("missing columns and beams should fail");
        fs::remove_file(&path).expect("temporary fixture should be removed");

        assert!(
            error
                .to_string()
                .contains("missing required structural layer")
        );
        assert!(error.to_string().contains("STR_COL"));
        assert!(error.to_string().contains("STR_BEAM"));
    }

    #[test]
    fn missing_file_returns_clean_error() {
        let path = temporary_path("does-not-exist");
        let (storeys, material) = explicit_inputs();
        let error = parse_dxf_layout(&path, storeys, material)
            .expect_err("a missing file should return a parser error");

        assert!(error.to_string().contains("failed to read DXF"));
        assert!(error.to_string().contains(path.to_string_lossy().as_ref()));
    }

    #[test]
    fn mm_scaled_dxf_matches_meter_fixture() {
        let fixture = fs::read_to_string(fixture_path("g3_villa_template.dxf"))
            .expect("meter fixture should be readable");
        let mut scaled = fixture.replace("$INSUNITS\n70\n6", "$INSUNITS\n70\n4");
        let lines: Vec<&str> = scaled.lines().collect();
        let mut scaled_lines: Vec<String> = Vec::new();
        let mut index = 0;
        while index < lines.len() {
            let code = lines[index].trim();
            scaled_lines.push(lines[index].to_string());
            if index + 1 < lines.len() && matches!(code, "10" | "20" | "11" | "21") {
                let value = lines[index + 1]
                    .trim()
                    .parse::<f64>()
                    .expect("coordinate value should be numeric");
                scaled_lines.push((value * 1000.0).to_string());
                index += 2;
            } else {
                index += 1;
            }
        }
        scaled = scaled_lines.join("\n");
        let path = temporary_path("mm-scaled");
        fs::write(&path, scaled).expect("mm fixture should be written");

        let (storeys, material) = explicit_inputs();
        let meter_spec = parse_dxf_layout(
            &fixture_path("g3_villa_template.dxf"),
            storeys.clone(),
            material.clone(),
        )
        .expect("meter fixture should parse");
        let mm_spec = parse_dxf_layout(&path, storeys, material).expect("mm fixture should parse");
        fs::remove_file(&path).expect("mm fixture should be removed");

        assert_eq!(mm_spec.plot, meter_spec.plot);
        assert_eq!(mm_spec.grid_axes, meter_spec.grid_axes);
        assert_eq!(mm_spec.columns.len(), meter_spec.columns.len());
        for (mm, meter) in mm_spec.columns.iter().zip(meter_spec.columns.iter()) {
            assert_eq!(mm.id, meter.id);
            assert!((mm.x_m - meter.x_m).abs() < 1e-9);
            assert!((mm.y_m - meter.y_m).abs() < 1e-9);
            assert!((mm.width_m - meter.width_m).abs() < 1e-9);
            assert!((mm.depth_m - meter.depth_m).abs() < 1e-9);
        }
        assert_eq!(mm_spec.beam_lengths_m, meter_spec.beam_lengths_m);
    }

    #[test]
    fn unitless_dxf_returns_clean_error() {
        let path = temporary_path("unitless");
        fs::write(
            &path,
            "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n0\n0\nENDSEC\n0\nEOF\n",
        )
        .expect("unitless fixture should be written");
        let (storeys, material) = explicit_inputs();
        let error =
            parse_dxf_layout(&path, storeys, material).expect_err("unitless DXF should fail");
        fs::remove_file(&path).expect("unitless fixture should be removed");
        assert!(error.to_string().contains("unitless"));
    }

    #[test]
    fn unsupported_dxf_unit_returns_clean_error() {
        let path = temporary_path("unsupported-unit");
        fs::write(
            &path,
            "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n1\n0\nENDSEC\n0\nEOF\n",
        )
        .expect("unsupported-unit fixture should be written");
        let (storeys, material) = explicit_inputs();
        let error = parse_dxf_layout(&path, storeys, material)
            .expect_err("unsupported DXF unit should fail");
        fs::remove_file(&path).expect("unsupported-unit fixture should be removed");
        assert!(error.to_string().contains("unsupported $INSUNITS code 1"));
    }

    #[test]
    fn storeys_and_material_are_required() {
        let path = fixture_path("g3_villa_template.dxf");
        let (_, material) = explicit_inputs();
        let error =
            parse_dxf_layout(&path, vec![], material).expect_err("missing storeys should fail");
        assert!(error.to_string().contains("storeys are required"));

        let (storeys, _) = explicit_inputs();
        let error = parse_dxf_layout(
            &path,
            storeys,
            MaterialSpec {
                concrete_grade: " ".to_string(),
                reinforcement_grade: "Fe500D".to_string(),
            },
        )
        .expect_err("missing material should fail");
        assert!(error.to_string().contains("material"));
    }
}

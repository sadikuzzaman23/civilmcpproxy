use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::is_codes::is456::{ConcreteVolumeInputs, calculate_concrete_volume};
use crate::schema::ProjectSpec;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SorRate {
    pub item: String,
    pub unit: String,
    pub rate_inr: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoqInputs {
    pub beam_volume_m3: f64,
    pub slab_volume_m3: f64,
    pub column_steel_kg_per_m3: f64,
    pub beam_steel_kg_per_m3: f64,
    pub slab_steel_kg_per_m3: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoqLineItem {
    pub item: String,
    pub unit: String,
    pub quantity: f64,
    pub rate_inr: f64,
    pub cost_inr: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoqEstimate {
    pub items: Vec<BoqLineItem>,
    pub concrete_volume_m3: f64,
    pub reinforcement_steel_kg: f64,
    pub total_cost_inr: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoqError {
    pub message: String,
}

impl BoqError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for BoqError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for BoqError {}

#[derive(Debug, Deserialize)]
struct SorCsvRow {
    item: String,
    unit: String,
    rate_inr: f64,
}

pub fn load_sor_rates(path: &Path) -> Result<Vec<SorRate>, BoqError> {
    let file = File::open(path).map_err(|error| {
        BoqError::new(format!(
            "failed to open SOR CSV '{}': {error}",
            path.display()
        ))
    })?;
    let mut reader = csv::Reader::from_reader(file);
    let mut rates = Vec::new();

    for row_result in reader.deserialize::<SorCsvRow>() {
        let row = row_result.map_err(|error| {
            BoqError::new(format!("corrupted SOR CSV '{}': {error}", path.display()))
        })?;
        if row.item.trim().is_empty() {
            return Err(BoqError::new(format!(
                "corrupted SOR CSV '{}': item must not be empty",
                path.display()
            )));
        }
        if !row.rate_inr.is_finite() || row.rate_inr < 0.0 {
            return Err(BoqError::new(format!(
                "corrupted SOR CSV '{}': rate_inr must be finite and non-negative",
                path.display()
            )));
        }
        rates.push(SorRate {
            item: row.item.trim().to_string(),
            unit: row.unit.trim().to_string(),
            rate_inr: row.rate_inr,
        });
    }

    if rates.is_empty() {
        return Err(BoqError::new(format!(
            "corrupted SOR CSV '{}': no rates found",
            path.display()
        )));
    }
    Ok(rates)
}

fn finite_non_negative(name: &str, value: f64) -> Result<f64, BoqError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(BoqError::new(format!(
            "{name} must be finite and non-negative"
        )))
    }
}

pub fn calculate_beam_volume_m3(
    beam_lengths_m: &[f64],
    width_m: f64,
    depth_m: f64,
) -> Result<f64, BoqError> {
    if !width_m.is_finite() || width_m <= 0.0 {
        return Err(BoqError::new(
            "beam width_m must be finite and greater than zero",
        ));
    }
    if !depth_m.is_finite() || depth_m <= 0.0 {
        return Err(BoqError::new(
            "beam depth_m must be finite and greater than zero",
        ));
    }
    if beam_lengths_m
        .iter()
        .any(|length| !length.is_finite() || *length < 0.0)
    {
        return Err(BoqError::new(
            "beam lengths must be finite and non-negative",
        ));
    }
    Ok(beam_lengths_m.iter().sum::<f64>() * width_m * depth_m)
}

pub fn calculate_slab_volume_m3(slab_thickness_m: f64, plan_area_m2: f64) -> Result<f64, BoqError> {
    if !slab_thickness_m.is_finite() || slab_thickness_m <= 0.0 {
        return Err(BoqError::new(
            "slab thickness_m must be finite and greater than zero",
        ));
    }
    if !plan_area_m2.is_finite() || plan_area_m2 <= 0.0 {
        return Err(BoqError::new(
            "plan area_m2 must be finite and greater than zero",
        ));
    }
    Ok(slab_thickness_m * plan_area_m2)
}

pub fn calculate_boq(
    spec: &ProjectSpec,
    inputs: &BoqInputs,
    rates: &[SorRate],
) -> Result<BoqEstimate, BoqError> {
    let beam_volume_m3 = finite_non_negative("beam volume", inputs.beam_volume_m3)?;
    let slab_volume_m3 = finite_non_negative("slab volume", inputs.slab_volume_m3)?;
    let column_ratio = finite_non_negative("column steel kg/m3", inputs.column_steel_kg_per_m3)?;
    let beam_ratio = finite_non_negative("beam steel kg/m3", inputs.beam_steel_kg_per_m3)?;
    let slab_ratio = finite_non_negative("slab steel kg/m3", inputs.slab_steel_kg_per_m3)?;

    let concrete_volume = calculate_concrete_volume(
        spec,
        ConcreteVolumeInputs {
            beam_volume_m3,
            slab_volume_m3,
        },
    )
    .map_err(|error| BoqError::new(error.message))?;

    let reinforcement_steel_kg = concrete_volume.column_volume_m3 * column_ratio
        + beam_volume_m3 * beam_ratio
        + slab_volume_m3 * slab_ratio;

    let concrete_rate = find_rate(rates, "Concrete")?;
    let steel_rate = find_rate(rates, "Steel")?;
    let concrete_cost = concrete_volume.total_volume_m3 * concrete_rate.rate_inr;
    let steel_cost = reinforcement_steel_kg * steel_rate.rate_inr;

    let items = vec![
        BoqLineItem {
            item: concrete_rate.item.clone(),
            unit: concrete_rate.unit.clone(),
            quantity: concrete_volume.total_volume_m3,
            rate_inr: concrete_rate.rate_inr,
            cost_inr: concrete_cost,
        },
        BoqLineItem {
            item: steel_rate.item.clone(),
            unit: steel_rate.unit.clone(),
            quantity: reinforcement_steel_kg,
            rate_inr: steel_rate.rate_inr,
            cost_inr: steel_cost,
        },
    ];

    Ok(BoqEstimate {
        items,
        concrete_volume_m3: concrete_volume.total_volume_m3,
        reinforcement_steel_kg,
        total_cost_inr: concrete_cost + steel_cost,
    })
}

fn find_rate<'a>(rates: &'a [SorRate], item: &str) -> Result<&'a SorRate, BoqError> {
    rates
        .iter()
        .find(|rate| rate.item.eq_ignore_ascii_case(item))
        .ok_or_else(|| BoqError::new(format!("SOR CSV is missing required item '{item}'")))
}

pub fn export_boq_json(estimate: &BoqEstimate) -> Result<String, BoqError> {
    serde_json::to_string_pretty(estimate)
        .map_err(|error| BoqError::new(format!("failed to serialize BOQ JSON: {error}")))
}

pub fn export_boq_csv(estimate: &BoqEstimate) -> Result<String, BoqError> {
    let mut writer = csv::WriterBuilder::new().from_writer(Vec::new());
    writer
        .write_record(["item", "unit", "quantity", "rate_inr", "cost_inr"])
        .map_err(|error| BoqError::new(format!("failed to create BOQ CSV: {error}")))?;
    for item in &estimate.items {
        writer
            .write_record([
                item.item.as_str(),
                item.unit.as_str(),
                &item.quantity.to_string(),
                &item.rate_inr.to_string(),
                &item.cost_inr.to_string(),
            ])
            .map_err(|error| BoqError::new(format!("failed to create BOQ CSV: {error}")))?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|error| BoqError::new(format!("failed to finalize BOQ CSV: {error}")))?;
    String::from_utf8(bytes)
        .map_err(|error| BoqError::new(format!("failed to encode BOQ CSV: {error}")))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{
        BoqInputs, SorRate, calculate_beam_volume_m3, calculate_boq, calculate_slab_volume_m3,
        export_boq_csv, export_boq_json, load_sor_rates,
    };
    use crate::schema::{ColumnNode, GridAxes, MaterialSpec, Plot, ProjectSpec, Setbacks, Storey};

    fn sample_spec() -> ProjectSpec {
        ProjectSpec {
            project_name: "test".to_string(),
            plot: Plot {
                length_m: 18.0,
                width_m: 12.0,
            },
            setbacks: Setbacks {
                front_m: 0.0,
                rear_m: 0.0,
                side_m: 0.0,
            },
            grid_axes: GridAxes {
                x_m: vec![0.0, 9.0],
                y_m: vec![0.0, 13.0],
            },
            columns: vec![ColumnNode {
                id: "C1".to_string(),
                x_m: 0.0,
                y_m: 0.0,
                width_m: 0.3,
                depth_m: 0.45,
                rotation_deg: 0.0,
            }],
            beam_lengths_m: vec![9.0],
            storeys: vec![Storey {
                name: "GF".to_string(),
                elevation_m: 0.0,
                height_m: 3.2,
            }],
            material: MaterialSpec {
                concrete_grade: "M25".to_string(),
                reinforcement_grade: "Fe500D".to_string(),
            },
            boq_summary: None,
        }
    }

    fn temporary_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("aec-core-{name}-{unique}.csv"))
    }

    #[test]
    fn calculates_total_cost_from_mock_sor() {
        let estimate = calculate_boq(
            &sample_spec(),
            &BoqInputs {
                beam_volume_m3: 1.0,
                slab_volume_m3: 2.0,
                column_steel_kg_per_m3: 120.0,
                beam_steel_kg_per_m3: 130.0,
                slab_steel_kg_per_m3: 140.0,
            },
            &[
                SorRate {
                    item: "Concrete".to_string(),
                    unit: "m3".to_string(),
                    rate_inr: 7000.0,
                },
                SorRate {
                    item: "Steel".to_string(),
                    unit: "kg".to_string(),
                    rate_inr: 70.0,
                },
            ],
        )
        .expect("BOQ inputs and rates should be valid");

        assert_eq!(estimate.concrete_volume_m3, 3.432);
        assert!((estimate.reinforcement_steel_kg - 461.84).abs() < 1e-9);
        assert!((estimate.total_cost_inr - 56352.8).abs() < 1e-9);

        let json = export_boq_json(&estimate).expect("JSON export should pass");
        assert!(json.contains("\"total_cost_inr\": 56352.8"));

        let csv = export_boq_csv(&estimate).expect("CSV export should pass");
        assert!(csv.contains("Concrete"));
        assert!(csv.contains("Steel"));
    }

    #[test]
    fn beam_and_slab_geometry_increases_concrete_volume() {
        let beam_volume =
            calculate_beam_volume_m3(&[9.0], 0.23, 0.45).expect("beam dimensions should be valid");
        let slab_volume =
            calculate_slab_volume_m3(0.15, 216.0).expect("slab dimensions should be valid");
        assert!((beam_volume - 0.9315).abs() < 1e-9);
        assert_eq!(slab_volume, 32.4);

        let rates = [
            SorRate {
                item: "Concrete".to_string(),
                unit: "m3".to_string(),
                rate_inr: 7000.0,
            },
            SorRate {
                item: "Steel".to_string(),
                unit: "kg".to_string(),
                rate_inr: 70.0,
            },
        ];
        let columns_only = calculate_boq(
            &sample_spec(),
            &BoqInputs {
                beam_volume_m3: 0.0,
                slab_volume_m3: 0.0,
                column_steel_kg_per_m3: 120.0,
                beam_steel_kg_per_m3: 130.0,
                slab_steel_kg_per_m3: 140.0,
            },
            &rates,
        )
        .expect("columns-only BOQ should pass");
        let beam_inclusive = calculate_boq(
            &sample_spec(),
            &BoqInputs {
                beam_volume_m3: beam_volume,
                slab_volume_m3: slab_volume,
                column_steel_kg_per_m3: 120.0,
                beam_steel_kg_per_m3: 130.0,
                slab_steel_kg_per_m3: 140.0,
            },
            &rates,
        )
        .expect("beam-inclusive BOQ should pass");

        assert!(beam_inclusive.concrete_volume_m3 > columns_only.concrete_volume_m3);
    }

    #[test]
    fn loads_mock_sor_and_rejects_missing_file() {
        let path = temporary_path("mock-sor");
        fs::write(&path, "item,unit,rate_inr\nConcrete,m3,7000\nSteel,kg,70\n")
            .expect("mock SOR should be written");
        let rates = load_sor_rates(&path).expect("mock SOR should load");
        fs::remove_file(&path).expect("mock SOR should be removed");

        assert_eq!(rates.len(), 2);

        let missing = temporary_path("missing-sor");
        let error = load_sor_rates(&missing).expect_err("missing SOR should fail");
        assert!(error.message.contains("failed to open SOR CSV"));
    }

    #[test]
    fn rejects_corrupted_sor_csv() {
        let path = temporary_path("corrupted-sor");
        fs::write(&path, "item,unit,rate_inr\nConcrete,m3,not-a-number\n")
            .expect("corrupted SOR should be written");
        let error = load_sor_rates(&path).expect_err("corrupted SOR should fail");
        fs::remove_file(&path).expect("corrupted SOR should be removed");

        assert!(error.message.contains("corrupted SOR CSV"));
    }
}

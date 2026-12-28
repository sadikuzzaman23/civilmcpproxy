use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::ProjectSpec;

const CONCRETE_VOLUME_CLAUSE_REF: &str =
    "IS 456:2000 preliminary quantity calculation: no member detailing clause";
const AXIAL_CAPACITY_CLAUSE_REF: &str = "IS 456:2000 Cl. 39.3";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ConcreteVolumeInputs {
    pub beam_volume_m3: f64,
    pub slab_volume_m3: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ConcreteVolumeResult {
    pub column_volume_m3: f64,
    pub beam_volume_m3: f64,
    pub slab_volume_m3: f64,
    pub total_volume_m3: f64,
    pub clause_ref: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AxialLoadCheckInput {
    pub width_m: f64,
    pub depth_m: f64,
    pub factored_axial_load_kn: f64,
    pub concrete_grade_mpa: f64,
    pub reinforcement_grade_mpa: f64,
    pub reinforcement_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AxialLoadCheckResult {
    pub concrete_area_m2: f64,
    pub steel_area_m2: f64,
    pub axial_capacity_kn: f64,
    pub factored_load_kn: f64,
    pub utilization_ratio: f64,
    pub compliant: bool,
    pub clause_ref: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CalculationError {
    pub message: String,
}

fn finite_non_negative(name: &str, value: f64) -> Result<f64, CalculationError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(CalculationError {
            message: format!("{name} must be a finite non-negative number"),
        })
    }
}

fn finite_positive(name: &str, value: f64) -> Result<f64, CalculationError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(CalculationError {
            message: format!("{name} must be a finite number greater than zero"),
        })
    }
}

pub fn column_concrete_volume(spec: &ProjectSpec) -> Result<f64, CalculationError> {
    let mut total_height_m = 0.0;
    for storey in &spec.storeys {
        total_height_m += finite_positive("storey height", storey.height_m)?;
    }

    let mut column_volume_m3 = 0.0;
    for column in &spec.columns {
        let width_m = finite_positive("column width", column.width_m)?;
        let depth_m = finite_positive("column depth", column.depth_m)?;
        column_volume_m3 += width_m * depth_m * total_height_m;
    }

    Ok(column_volume_m3)
}

pub fn calculate_concrete_volume(
    spec: &ProjectSpec,
    inputs: ConcreteVolumeInputs,
) -> Result<ConcreteVolumeResult, CalculationError> {
    let beam_volume_m3 = finite_non_negative("beam volume", inputs.beam_volume_m3)?;
    let slab_volume_m3 = finite_non_negative("slab volume", inputs.slab_volume_m3)?;
    let column_volume_m3 = column_concrete_volume(spec)?;

    Ok(ConcreteVolumeResult {
        column_volume_m3,
        beam_volume_m3,
        slab_volume_m3,
        total_volume_m3: column_volume_m3 + beam_volume_m3 + slab_volume_m3,
        clause_ref: CONCRETE_VOLUME_CLAUSE_REF.to_string(),
    })
}

pub fn calculate_axial_load_check(
    input: AxialLoadCheckInput,
) -> Result<AxialLoadCheckResult, CalculationError> {
    let width_m = finite_positive("column width", input.width_m)?;
    let depth_m = finite_positive("column depth", input.depth_m)?;
    let factored_load_kn =
        finite_non_negative("factored axial load", input.factored_axial_load_kn)?;
    let fck_mpa = finite_positive("concrete grade", input.concrete_grade_mpa)?;
    let fy_mpa = finite_positive("reinforcement grade", input.reinforcement_grade_mpa)?;
    let reinforcement_ratio =
        finite_non_negative("reinforcement ratio", input.reinforcement_ratio)?;
    if reinforcement_ratio >= 1.0 {
        return Err(CalculationError {
            message: "reinforcement ratio must be between zero and one".to_string(),
        });
    }

    let gross_area_m2 = width_m * depth_m;
    let steel_area_m2 = gross_area_m2 * reinforcement_ratio;
    let concrete_area_m2 = gross_area_m2 - steel_area_m2;
    let capacity_kn = (0.4 * fck_mpa * concrete_area_m2 + 0.67 * fy_mpa * steel_area_m2) * 1000.0;

    let utilization_ratio = if factored_load_kn == 0.0 {
        0.0
    } else {
        factored_load_kn / capacity_kn
    };

    Ok(AxialLoadCheckResult {
        concrete_area_m2,
        steel_area_m2,
        axial_capacity_kn: capacity_kn,
        factored_load_kn,
        utilization_ratio,
        compliant: factored_load_kn <= capacity_kn,
        clause_ref: AXIAL_CAPACITY_CLAUSE_REF.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        AxialLoadCheckInput, ConcreteVolumeInputs, calculate_axial_load_check,
        calculate_concrete_volume,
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
            beam_lengths_m: Vec::new(),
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

    #[test]
    fn calculates_column_concrete_volume() {
        let result = calculate_concrete_volume(
            &sample_spec(),
            ConcreteVolumeInputs {
                beam_volume_m3: 1.0,
                slab_volume_m3: 2.0,
            },
        )
        .expect("valid concrete inputs should pass");

        assert!((result.column_volume_m3 - 0.432).abs() < 1e-9);
        assert_eq!(result.total_volume_m3, 3.432);
    }

    #[test]
    fn calculates_axial_capacity_and_utilization() {
        let result = calculate_axial_load_check(AxialLoadCheckInput {
            width_m: 0.3,
            depth_m: 0.45,
            factored_axial_load_kn: 500.0,
            concrete_grade_mpa: 25.0,
            reinforcement_grade_mpa: 500.0,
            reinforcement_ratio: 0.01,
        })
        .expect("valid axial inputs should pass");

        assert!(result.axial_capacity_kn > 500.0);
        assert!(result.compliant);
        assert_eq!(result.clause_ref, "IS 456:2000 Cl. 39.3");
    }

    #[test]
    fn rejects_invalid_reinforcement_ratio() {
        let error = calculate_axial_load_check(AxialLoadCheckInput {
            width_m: 0.3,
            depth_m: 0.45,
            factored_axial_load_kn: 500.0,
            concrete_grade_mpa: 25.0,
            reinforcement_grade_mpa: 500.0,
            reinforcement_ratio: 1.0,
        })
        .expect_err("100 percent reinforcement ratio should fail");

        assert!(error.message.contains("reinforcement ratio"));
    }
}

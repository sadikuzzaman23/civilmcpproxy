use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::{Plot, Setbacks};

const GMDA_CLAUSE_REF: &str =
    "Local GMDA/Assam setback rule: not independently verified in this implementation";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetbackResult {
    pub compliant: bool,
    pub buildable_length_m: f64,
    pub buildable_width_m: f64,
    pub buildable_area_m2: f64,
    pub ground_coverage_percent: f64,
    pub clause_ref: String,
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetbackError {
    pub message: String,
}

fn finite_positive(name: &str, value: f64) -> Result<f64, SetbackError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(SetbackError {
            message: format!("{name} must be a finite number greater than zero"),
        })
    }
}

fn finite_non_negative(name: &str, value: f64) -> Result<f64, SetbackError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(SetbackError {
            message: format!("{name} must be a finite non-negative number"),
        })
    }
}

/// Applies front/rear setbacks along the plot length and both side setbacks
/// along the plot width. The final local rule must be supplied and signed off
/// before real-world use.
pub fn check_setbacks(plot: &Plot, setbacks: &Setbacks) -> Result<SetbackResult, SetbackError> {
    let length_m = finite_positive("plot length_m", plot.length_m)?;
    let width_m = finite_positive("plot width_m", plot.width_m)?;
    let front_m = finite_non_negative("front setback", setbacks.front_m)?;
    let rear_m = finite_non_negative("rear setback", setbacks.rear_m)?;
    let side_m = finite_non_negative("side setback", setbacks.side_m)?;

    let buildable_length_m = length_m - front_m - rear_m;
    let buildable_width_m = width_m - (2.0 * side_m);
    if buildable_length_m < 0.0 {
        return Err(SetbackError {
            message: "front plus rear setbacks exceed plot length".to_string(),
        });
    }
    if buildable_width_m < 0.0 {
        return Err(SetbackError {
            message: "two side setbacks exceed plot width".to_string(),
        });
    }

    let buildable_area_m2 = buildable_length_m * buildable_width_m;
    let plot_area_m2 = length_m * width_m;
    let ground_coverage_percent = (buildable_area_m2 / plot_area_m2) * 100.0;

    Ok(SetbackResult {
        compliant: buildable_length_m > 0.0 && buildable_width_m > 0.0,
        buildable_length_m,
        buildable_width_m,
        buildable_area_m2,
        ground_coverage_percent,
        clause_ref: GMDA_CLAUSE_REF.to_string(),
        assumptions: vec![
            "Front/rear setbacks are applied along plot length".to_string(),
            "Side setback is applied to both sides of plot width".to_string(),
            "Ground coverage uses the full rectangular buildable rectangle".to_string(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::check_setbacks;
    use crate::schema::{Plot, Setbacks};

    #[test]
    fn calculates_rectangular_buildable_zone() {
        let result = check_setbacks(
            &Plot {
                length_m: 18.0,
                width_m: 12.0,
            },
            &Setbacks {
                front_m: 3.0,
                rear_m: 2.0,
                side_m: 1.5,
            },
        )
        .expect("setbacks should be valid");

        assert_eq!(result.buildable_length_m, 13.0);
        assert_eq!(result.buildable_width_m, 9.0);
        assert_eq!(result.buildable_area_m2, 117.0);
        assert!((result.ground_coverage_percent - 54.166666666666664).abs() < 1e-9);
    }

    #[test]
    fn rejects_oversized_setbacks() {
        let error = check_setbacks(
            &Plot {
                length_m: 10.0,
                width_m: 8.0,
            },
            &Setbacks {
                front_m: 6.0,
                rear_m: 5.0,
                side_m: 1.0,
            },
        )
        .expect_err("oversized setbacks should fail");

        assert!(error.message.contains("exceed plot length"));
    }
}

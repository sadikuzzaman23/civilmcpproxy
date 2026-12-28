use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::schema::{Plot, Setbacks};

const GMDA_CLAUSE_REF: &str =
    "Local GMDA/Assam setback rule: not independently verified in this implementation";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SetbackResult {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliant: Option<bool>,
    pub buildable_length_m: f64,
    pub buildable_width_m: f64,
    pub buildable_area_m2: f64,
    pub ground_coverage_percent: f64,
    pub clause_ref: String,
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GmdaRules {
    #[serde(alias = "min_front_m", alias = "front_setback_m")]
    pub min_front_setback_m: f64,
    #[serde(alias = "min_rear_m", alias = "rear_setback_m")]
    pub min_rear_setback_m: f64,
    #[serde(alias = "min_side_m", alias = "side_setback_m")]
    pub min_side_setback_m: f64,
    #[serde(alias = "max_coverage_percent")]
    pub max_ground_coverage_percent: f64,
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
    check_setbacks_with_rules(plot, setbacks, None)
}

pub fn check_setbacks_with_rules(
    plot: &Plot,
    setbacks: &Setbacks,
    rules_path: Option<&Path>,
) -> Result<SetbackResult, SetbackError> {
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

    let (status, compliant, clause_ref) = match rules_path {
        None => (
            "unverified_no_ruleset".to_string(),
            None,
            GMDA_CLAUSE_REF.to_string(),
        ),
        Some(path) => {
            let text = fs::read_to_string(path).map_err(|error| SetbackError {
                message: format!("failed to read GMDA rules '{}': {error}", path.display()),
            })?;
            let rules: GmdaRules = serde_json::from_str(&text).map_err(|error| SetbackError {
                message: format!("invalid GMDA rules '{}': {error}", path.display()),
            })?;
            for (name, value) in [
                ("min front setback", rules.min_front_setback_m),
                ("min rear setback", rules.min_rear_setback_m),
                ("min side setback", rules.min_side_setback_m),
                (
                    "max ground coverage percent",
                    rules.max_ground_coverage_percent,
                ),
            ] {
                if !value.is_finite() || value < 0.0 {
                    return Err(SetbackError {
                        message: format!("{name} must be finite and non-negative"),
                    });
                }
            }
            let coverage_ok = ground_coverage_percent <= rules.max_ground_coverage_percent;
            let setbacks_ok = setbacks.front_m >= rules.min_front_setback_m
                && setbacks.rear_m >= rules.min_rear_setback_m
                && setbacks.side_m >= rules.min_side_setback_m;
            let compliant = coverage_ok && setbacks_ok;
            (
                if compliant {
                    "compliant".to_string()
                } else {
                    "non_compliant".to_string()
                },
                Some(compliant),
                format!("Configured GMDA ruleset: {}", path.display()),
            )
        }
    };

    Ok(SetbackResult {
        status,
        compliant,
        buildable_length_m,
        buildable_width_m,
        buildable_area_m2,
        ground_coverage_percent,
        clause_ref,
        assumptions: vec![
            "Front/rear setbacks are applied along plot length".to_string(),
            "Side setback is applied to both sides of plot width".to_string(),
            "Ground coverage uses the full rectangular buildable rectangle".to_string(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::{check_setbacks, check_setbacks_with_rules};
    use crate::schema::{Plot, Setbacks};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_rules_path(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("aec-core-{name}-{unique}.json"))
    }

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
        assert_eq!(result.status, "unverified_no_ruleset");
        assert_eq!(result.compliant, None);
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

    #[test]
    fn zero_setbacks_and_full_coverage_are_unverified_without_rules() {
        let result = check_setbacks(
            &Plot {
                length_m: 10.0,
                width_m: 8.0,
            },
            &Setbacks {
                front_m: 0.0,
                rear_m: 0.0,
                side_m: 0.0,
            },
        )
        .expect("setbacks should be geometrically valid");

        assert_eq!(result.status, "unverified_no_ruleset");
        assert_eq!(result.compliant, None);
        assert_eq!(result.ground_coverage_percent, 100.0);
    }

    #[test]
    fn failing_supplied_rules_are_non_compliant() {
        let path = temporary_rules_path("gmda-rules");
        fs::write(
            &path,
            r#"{
                "min_front_setback_m": 3.0,
                "min_rear_setback_m": 2.0,
                "min_side_setback_m": 1.5,
                "max_ground_coverage_percent": 50.0
            }"#,
        )
        .expect("rules fixture should be written");

        let result = check_setbacks_with_rules(
            &Plot {
                length_m: 18.0,
                width_m: 12.0,
            },
            &Setbacks {
                front_m: 0.0,
                rear_m: 0.0,
                side_m: 0.0,
            },
            Some(path.as_path()),
        )
        .expect("setbacks should be geometrically valid");
        fs::remove_file(path).expect("rules fixture should be removed");

        assert_eq!(result.status, "non_compliant");
        assert_eq!(result.compliant, Some(false));
    }
}

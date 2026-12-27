use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const REVIEW_THRESHOLD_PERCENT: f64 = 10.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EtabsResults {
    pub schema_version: u32,
    pub source: String,
    pub units: EtabsUnits,
    pub load_cases: Vec<String>,
    pub ground_story: String,
    pub base_reactions: Vec<BaseReaction>,
    pub column_axial_loads: Vec<ColumnAxialLoad>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EtabsUnits {
    pub force: String,
    pub length: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BaseReaction {
    pub load_case: String,
    pub step_type: String,
    pub step_number: f64,
    pub vx_kn: f64,
    pub vy_kn: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ColumnAxialLoad {
    pub name: String,
    pub label: String,
    pub story: String,
    pub load_case: String,
    pub step_type: String,
    pub step_number: f64,
    pub p_kn: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AxisComparison {
    pub axis: String,
    pub rust_base_shear_kn: f64,
    pub etabs_base_reaction_kn: f64,
    pub percent_delta: f64,
    pub status: String,
    pub governing_load_case: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EtabsComparison {
    pub status: String,
    pub review_threshold_percent: f64,
    pub axes: Vec<AxisComparison>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EtabsComparisonError {
    pub message: String,
}

impl EtabsComparisonError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for EtabsComparisonError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for EtabsComparisonError {}

pub fn read_etabs_results(path: &Path) -> Result<EtabsResults, EtabsComparisonError> {
    let text = fs::read_to_string(path).map_err(|error| {
        EtabsComparisonError::new(format!(
            "failed to read ETABS results '{}': {error}",
            path.display()
        ))
    })?;
    serde_json::from_str(&text).map_err(|error| {
        EtabsComparisonError::new(format!(
            "invalid ETABS results JSON '{}': {error}",
            path.display()
        ))
    })
}

pub fn compare_etabs(
    rust_base_shear_kn: f64,
    etabs_results: &EtabsResults,
) -> Result<EtabsComparison, EtabsComparisonError> {
    if !rust_base_shear_kn.is_finite() || rust_base_shear_kn <= 0.0 {
        return Err(EtabsComparisonError::new(
            "Rust base shear must be finite and greater than zero",
        ));
    }
    if etabs_results.units.force != "kN" {
        return Err(EtabsComparisonError::new(format!(
            "ETABS force unit must be kN, found '{}'",
            etabs_results.units.force
        )));
    }
    if etabs_results.base_reactions.is_empty() {
        return Err(EtabsComparisonError::new(
            "ETABS results contain no base reactions",
        ));
    }

    let mut axes = Vec::with_capacity(2);
    for axis in ["X", "Y"] {
        let get_reaction = |reaction: &BaseReaction| {
            if axis == "X" {
                reaction.vx_kn
            } else {
                reaction.vy_kn
            }
        };
        let governing = etabs_results
            .base_reactions
            .iter()
            .filter(|reaction| get_reaction(reaction).is_finite())
            .max_by(|left, right| {
                get_reaction(left)
                    .abs()
                    .total_cmp(&get_reaction(right).abs())
            })
            .ok_or_else(|| {
                EtabsComparisonError::new(format!(
                    "ETABS base reactions contain no finite {axis} values"
                ))
            })?;
        let etabs_base_reaction_kn = get_reaction(governing);
        let percent_delta = ((etabs_base_reaction_kn.abs() - rust_base_shear_kn).abs()
            / rust_base_shear_kn)
            * 100.0;
        let status = if percent_delta > REVIEW_THRESHOLD_PERCENT {
            "REVIEW"
        } else {
            "ALIGNED"
        };

        axes.push(AxisComparison {
            axis: axis.to_string(),
            rust_base_shear_kn,
            etabs_base_reaction_kn,
            percent_delta,
            status: status.to_string(),
            governing_load_case: governing.load_case.clone(),
        });
    }

    let status = if axes.iter().any(|axis| axis.status == "REVIEW") {
        "REVIEW"
    } else {
        "ALIGNED"
    };

    Ok(EtabsComparison {
        status: status.to_string(),
        review_threshold_percent: REVIEW_THRESHOLD_PERCENT,
        axes,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{BaseReaction, EtabsResults, EtabsUnits, compare_etabs, read_etabs_results};

    fn sample_results(vx_kn: f64, vy_kn: f64) -> EtabsResults {
        EtabsResults {
            schema_version: 1,
            source: "ETABS OAPI".to_string(),
            units: EtabsUnits {
                force: "kN".to_string(),
                length: "m".to_string(),
            },
            load_cases: vec!["EQX".to_string(), "EQY".to_string()],
            ground_story: "GF".to_string(),
            base_reactions: vec![BaseReaction {
                load_case: "EQX".to_string(),
                step_type: "Max".to_string(),
                step_number: 0.0,
                vx_kn,
                vy_kn,
            }],
            column_axial_loads: Vec::new(),
        }
    }

    #[test]
    fn classifies_ten_percent_as_aligned_and_greater_as_review() {
        let comparison = compare_etabs(100.0, &sample_results(-90.0, 111.0))
            .expect("finite kN results should compare");

        assert_eq!(comparison.axes[0].status, "ALIGNED");
        assert_eq!(comparison.axes[0].percent_delta, 10.0);
        assert_eq!(comparison.axes[1].status, "REVIEW");
        assert_eq!(comparison.status, "REVIEW");
    }

    #[test]
    fn compares_peak_absolute_reactions_and_reports_the_governing_case() {
        let mut results = sample_results(-90.0, -95.0);
        results.base_reactions.push(BaseReaction {
            load_case: "EQX_PEAK".to_string(),
            step_type: "Max".to_string(),
            step_number: 0.0,
            vx_kn: 110.0,
            vy_kn: 80.0,
        });

        let comparison = compare_etabs(100.0, &results).expect("finite kN results should compare");

        assert_eq!(comparison.axes[0].etabs_base_reaction_kn, 110.0);
        assert_eq!(comparison.axes[0].governing_load_case, "EQX_PEAK");
        assert_eq!(comparison.axes[1].etabs_base_reaction_kn, -95.0);
        assert_eq!(comparison.axes[1].governing_load_case, "EQX");
    }

    #[test]
    fn reads_etabs_results_json_from_a_file() {
        let path = std::env::temp_dir().join(format!(
            "aec-core-etabs-results-{}.json",
            std::process::id()
        ));
        let results = sample_results(100.0, 100.0);
        fs::write(
            &path,
            serde_json::to_vec(&results).expect("sample results should serialize"),
        )
        .expect("sample results should be written");

        let parsed = read_etabs_results(&path).expect("valid results JSON should parse");
        fs::remove_file(path).expect("temporary results file should be removed");

        assert_eq!(parsed, results);
    }

    #[test]
    fn rejects_non_kn_results_and_zero_reference() {
        let mut results = sample_results(100.0, 100.0);
        results.units.force = "N".to_string();
        assert!(
            compare_etabs(100.0, &results)
                .expect_err("wrong force units should fail")
                .message
                .contains("must be kN")
        );

        assert!(
            compare_etabs(0.0, &sample_results(100.0, 100.0))
                .expect_err("zero reference should fail")
                .message
                .contains("greater than zero")
        );
    }
}

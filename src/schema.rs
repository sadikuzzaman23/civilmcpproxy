use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

fn de_finite<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = f64::deserialize(deserializer)?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(serde::de::Error::custom("value must be a finite number"))
    }
}

fn de_positive<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = de_finite(deserializer)?;
    if value > 0.0 {
        Ok(value)
    } else {
        Err(serde::de::Error::custom(
            "value must be finite and greater than zero",
        ))
    }
}

fn de_non_negative<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = de_finite(deserializer)?;
    if value >= 0.0 {
        Ok(value)
    } else {
        Err(serde::de::Error::custom(
            "value must be finite and non-negative",
        ))
    }
}

fn de_finite_vec<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let values = Vec::<f64>::deserialize(deserializer)?;
    if values.iter().all(|value| value.is_finite()) {
        Ok(values)
    } else {
        Err(serde::de::Error::custom(
            "all grid coordinates must be finite",
        ))
    }
}

/// Shared project data exchanged by the Rust core and its integration bridges.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ProjectSpec {
    /// Human-readable project name.
    pub project_name: String,
    pub plot: Plot,
    pub setbacks: Setbacks,
    pub grid_axes: GridAxes,
    pub columns: Vec<ColumnNode>,
    /// Actual beam centreline lengths extracted from STR_BEAM, in metres.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beam_lengths_m: Vec<f64>,
    pub storeys: Vec<Storey>,
    pub material: MaterialSpec,
    /// Optional quantity and cost summary when one has been calculated.
    #[serde(default)]
    pub boq_summary: Option<BoqSummary>,
}

/// Plot boundary dimensions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Plot {
    /// Plot length in metres; must be greater than zero.
    #[serde(deserialize_with = "de_positive")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub length_m: f64,
    /// Plot width in metres; must be greater than zero.
    #[serde(deserialize_with = "de_positive")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub width_m: f64,
}

/// Required distances from the plot boundary, in metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Setbacks {
    /// Front setback; must be non-negative.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub front_m: f64,
    /// Rear setback; must be non-negative.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub rear_m: f64,
    /// Side setback; must be non-negative.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub side_m: f64,
}

/// Coordinate axes of the structural grid, in metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GridAxes {
    /// X coordinates; every value must be finite.
    #[serde(deserialize_with = "de_finite_vec")]
    pub x_m: Vec<f64>,
    /// Y coordinates; every value must be finite.
    #[serde(deserialize_with = "de_finite_vec")]
    pub y_m: Vec<f64>,
}

/// Rectangular column location and section dimensions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ColumnNode {
    /// Stable identifier for this column.
    pub id: String,
    /// X coordinate in metres.
    #[serde(deserialize_with = "de_finite")]
    pub x_m: f64,
    /// Y coordinate in metres.
    #[serde(deserialize_with = "de_finite")]
    pub y_m: f64,
    /// Section width in metres; must be greater than zero.
    #[serde(deserialize_with = "de_positive")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub width_m: f64,
    /// Section depth in metres; must be greater than zero.
    #[serde(deserialize_with = "de_positive")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub depth_m: f64,
    /// Rotation in degrees.
    #[serde(deserialize_with = "de_finite")]
    pub rotation_deg: f64,
}

/// A building storey and its vertical extent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Storey {
    /// Human-readable storey name.
    pub name: String,
    /// Storey elevation in metres; may be negative for below-grade levels.
    #[serde(deserialize_with = "de_finite")]
    pub elevation_m: f64,
    /// Storey height in metres; must be greater than zero.
    #[serde(deserialize_with = "de_positive")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub height_m: f64,
}

/// Material grade labels used by the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MaterialSpec {
    /// Concrete grade label, for example M25.
    pub concrete_grade: String,
    /// Reinforcement grade label, for example Fe500D.
    pub reinforcement_grade: String,
}

/// Non-negative quantities and estimated cost for a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoqSummary {
    /// Concrete volume in cubic metres.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub concrete_volume_m3: f64,
    /// Reinforcement steel mass in kilograms.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub reinforcement_steel_kg: f64,
    /// Estimated total cost in Indian rupees.
    #[serde(deserialize_with = "de_non_negative")]
    #[schemars(range(min = 0.0))]
    pub total_cost_inr: f64,
}

#[cfg(test)]
mod tests {
    use super::ProjectSpec;
    use serde_json::{Value, json};

    const G3_VILLA: &str = r#"
    {
        "project_name": "G+3 schema fixture",
        "plot": { "length_m": 18.0, "width_m": 12.0 },
        "setbacks": { "front_m": 0.0, "rear_m": 0.0, "side_m": 0.0 },
        "grid_axes": {
            "x_m": [0.0, 3.2, 6.8, 9.0],
            "y_m": [0.0, 4.0, 8.0, 13.0]
        },
        "columns": [{
            "id": "C1",
            "x_m": 0.0,
            "y_m": 0.0,
            "width_m": 0.3,
            "depth_m": 0.45,
            "rotation_deg": 0.0
        }],
        "storeys": [
            { "name": "GF", "elevation_m": 0.0, "height_m": 3.2 },
            { "name": "1F", "elevation_m": 3.2, "height_m": 3.3 },
            { "name": "2F", "elevation_m": 6.5, "height_m": 3.3 },
            { "name": "3F", "elevation_m": 9.8, "height_m": 3.3 }
        ],
        "material": {
            "concrete_grade": "M25",
            "reinforcement_grade": "Fe500D"
        },
        "boq_summary": {
            "concrete_volume_m3": 0.0,
            "reinforcement_steel_kg": 0.0,
            "total_cost_inr": 0.0
        }
    }
    "#;

    #[test]
    fn round_trips_g3_project_with_non_uniform_grid_axes() {
        let original: Value = serde_json::from_str(G3_VILLA).unwrap();
        let spec: ProjectSpec = serde_json::from_value(original.clone()).unwrap();
        let serialized = serde_json::to_value(&spec).unwrap();
        let restored: ProjectSpec = serde_json::from_value(serialized.clone()).unwrap();

        assert_eq!(spec, restored);
        assert_eq!(original, serialized);
        assert_eq!(spec.grid_axes.x_m, [0.0, 3.2, 6.8, 9.0]);
    }

    #[test]
    fn accepts_project_without_boq_summary() {
        let mut sample: Value = serde_json::from_str(G3_VILLA).unwrap();
        sample.as_object_mut().unwrap().remove("boq_summary");

        let spec: ProjectSpec = serde_json::from_value(sample).unwrap();

        assert_eq!(spec.boq_summary, None);
    }

    #[test]
    fn rejects_negative_and_zero_positive_dimensions() {
        for (path, invalid_value) in [
            ("/plot/length_m", json!(-18.0)),
            ("/plot/width_m", json!(0.0)),
            ("/setbacks/front_m", json!(-0.1)),
            ("/columns/0/depth_m", json!(-0.45)),
            ("/storeys/0/height_m", json!(0.0)),
            ("/boq_summary/total_cost_inr", json!(-1.0)),
        ] {
            let mut sample: Value = serde_json::from_str(G3_VILLA).unwrap();
            sample.pointer_mut(path).unwrap().clone_from(&invalid_value);

            assert!(
                serde_json::from_value::<ProjectSpec>(sample).is_err(),
                "expected {path} = {invalid_value} to be rejected"
            );
        }
    }

    #[test]
    fn allows_zero_setbacks_and_negative_coordinates_elevations_and_rotations() {
        let mut sample: Value = serde_json::from_str(G3_VILLA).unwrap();
        sample["columns"][0]["x_m"] = json!(-1.0);
        sample["columns"][0]["rotation_deg"] = json!(-90.0);
        sample["storeys"][0]["elevation_m"] = json!(-3.0);

        let spec: ProjectSpec = serde_json::from_value(sample).unwrap();

        assert_eq!(spec.setbacks.front_m, 0.0);
        assert_eq!(spec.columns[0].x_m, -1.0);
        assert_eq!(spec.columns[0].rotation_deg, -90.0);
        assert_eq!(spec.storeys[0].elevation_m, -3.0);
    }

    #[test]
    fn generated_schema_exposes_dimension_constraints_and_optional_boq() {
        let schema = serde_json::to_value(schemars::schema_for!(ProjectSpec)).unwrap();
        let plot = &schema["$defs"]["Plot"];
        let setbacks = &schema["$defs"]["Setbacks"];
        let required = schema["required"].as_array().unwrap();

        assert_eq!(
            plot["properties"]["length_m"]["exclusiveMinimum"],
            json!(0.0)
        );
        assert!(
            plot["properties"]["length_m"]["description"]
                .as_str()
                .is_some()
        );
        assert_eq!(setbacks["properties"]["front_m"]["minimum"], json!(0.0));
        assert!(!required.iter().any(|field| field == "boq_summary"));
    }
}

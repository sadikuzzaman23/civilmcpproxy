use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const AH_CLAUSE_REF: &str = "IS 1893 (Part 1):2016 Cl. 7.6.1";
const VB_CLAUSE_REF: &str = "IS 1893 (Part 1):2016 Cl. 7.7.1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeismicParameters {
    pub zone_factor_z: f64,
    pub importance_factor_i: f64,
    pub response_reduction_r: f64,
    pub spectral_ratio_sa_g: f64,
    pub seismic_weight_kn: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeismicResult {
    pub design_horizontal_acceleration_ah: f64,
    pub base_shear_vb_kn: f64,
    pub ah_clause_ref: String,
    pub vb_clause_ref: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeismicError {
    pub message: String,
}

fn validate(name: &str, value: f64, inclusive_min: f64) -> Result<f64, SeismicError> {
    if value.is_finite() && value >= inclusive_min {
        Ok(value)
    } else {
        Err(SeismicError {
            message: format!(
                "{name} must be a finite number greater than or equal to {inclusive_min}"
            ),
        })
    }
}

fn validate_positive(name: &str, value: f64) -> Result<f64, SeismicError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(SeismicError {
            message: format!("{name} must be a finite number greater than zero"),
        })
    }
}

pub fn guwahati_zone_v_weighted() -> SeismicParameters {
    SeismicParameters {
        zone_factor_z: 0.36,
        importance_factor_i: 1.2,
        response_reduction_r: 5.0,
        spectral_ratio_sa_g: 2.5,
        seismic_weight_kn: 0.0,
    }
}

pub fn calculate_seismic_base_shear(
    parameters: SeismicParameters,
) -> Result<SeismicResult, SeismicError> {
    let z = validate_positive("zone factor Z", parameters.zone_factor_z)?;
    let i = validate_positive("importance factor I", parameters.importance_factor_i)?;
    let r = validate(
        "response reduction R",
        parameters.response_reduction_r,
        f64::MIN_POSITIVE,
    )?;
    let sa_g = validate_positive(
        "spectral acceleration ratio Sa/g",
        parameters.spectral_ratio_sa_g,
    )?;
    let weight_kn = validate(
        "seismic weight W",
        parameters.seismic_weight_kn,
        f64::MIN_POSITIVE,
    )?;

    let ah = (z / 2.0) * (i / r) * sa_g;
    let base_shear_vb_kn = ah * weight_kn;

    Ok(SeismicResult {
        design_horizontal_acceleration_ah: ah,
        base_shear_vb_kn,
        ah_clause_ref: AH_CLAUSE_REF.to_string(),
        vb_clause_ref: VB_CLAUSE_REF.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{calculate_seismic_base_shear, guwahati_zone_v_weighted};

    #[test]
    fn guwahati_zone_v_example_matches_formula() {
        let mut parameters = guwahati_zone_v_weighted();
        parameters.seismic_weight_kn = 1000.0;
        let result =
            calculate_seismic_base_shear(parameters).expect("valid seismic inputs should pass");

        assert!((result.design_horizontal_acceleration_ah - 0.108).abs() < 1e-9);
        assert!((result.base_shear_vb_kn - 108.0).abs() < 1e-9);
        assert_eq!(result.ah_clause_ref, "IS 1893 (Part 1):2016 Cl. 7.6.1");
        assert_eq!(result.vb_clause_ref, "IS 1893 (Part 1):2016 Cl. 7.7.1");
    }

    #[test]
    fn rejects_zero_weight_and_response_reduction() {
        let mut parameters = guwahati_zone_v_weighted();
        parameters.response_reduction_r = 0.0;
        let error = calculate_seismic_base_shear(parameters).expect_err("R=0 must be rejected");
        assert!(error.message.contains("response reduction R"));

        let mut parameters = guwahati_zone_v_weighted();
        parameters.seismic_weight_kn = 0.0;
        let error = calculate_seismic_base_shear(parameters).expect_err("W=0 must be rejected");
        assert!(error.message.contains("seismic weight W"));
    }

    #[test]
    fn rejects_zero_zone_factor() {
        let mut parameters = guwahati_zone_v_weighted();
        parameters.zone_factor_z = 0.0;

        let error = calculate_seismic_base_shear(parameters).expect_err("Z=0 must be rejected");
        assert!(error.message.contains("zone factor Z"));
    }
}

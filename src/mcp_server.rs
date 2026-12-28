use std::path::Path;

use rmcp::{
    Json, ServerHandler, handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters, tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    boq::{
        BoqEstimate, BoqInputs, calculate_beam_volume_m3, calculate_boq, calculate_slab_volume_m3,
        load_sor_rates,
    },
    dxf_parser::parse_dxf_layout,
    is_codes::{
        gmda::{SetbackResult, check_setbacks_with_rules},
        is1893::{SeismicParameters, SeismicResult, calculate_seismic_base_shear},
    },
    schema::{MaterialSpec, Plot, ProjectSpec, Setbacks, Storey},
};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ParseDxfLayoutRequest {
    pub dxf_path: String,
    pub storeys: Vec<Storey>,
    pub material: MaterialSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CheckGmdaSetbacksRequest {
    pub plot_l: f64,
    pub plot_w: f64,
    pub front: f64,
    pub rear: f64,
    pub side: f64,
    pub rules_json_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CalculateSeismicBaseShearRequest {
    pub weight_kn: f64,
    pub z: f64,
    pub i: f64,
    pub r: f64,
    pub sa_g: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EstimateBoqRequest {
    pub spec_json: String,
    pub sor_csv_path: String,
    pub beam_width_m: f64,
    pub beam_depth_m: f64,
    pub slab_thickness_m: f64,
    pub plan_area_m2: f64,
    pub column_steel_kg_per_m3: f64,
    pub beam_steel_kg_per_m3: f64,
    pub slab_steel_kg_per_m3: f64,
}

#[derive(Debug, Clone)]
pub struct AecCoreServer {
    tool_router: ToolRouter<Self>,
}

impl AecCoreServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

impl Default for AecCoreServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_router(router = tool_router)]
impl AecCoreServer {
    #[tool(
        name = "parse_dxf_layout",
        description = "Parse a 2D structural DXF file into the shared engineering JSON model."
    )]
    pub async fn parse_dxf_layout(
        &self,
        Parameters(request): Parameters<ParseDxfLayoutRequest>,
    ) -> Result<Json<ProjectSpec>, String> {
        parse_dxf_layout(
            Path::new(&request.dxf_path),
            request.storeys,
            request.material,
        )
        .map(Json)
        .map_err(|error| error.to_string())
    }

    #[tool(
        name = "check_gmda_setbacks",
        description = "Check rectangular plot setbacks and return the buildable zone."
    )]
    pub async fn check_gmda_setbacks(
        &self,
        Parameters(request): Parameters<CheckGmdaSetbacksRequest>,
    ) -> Result<Json<SetbackResult>, String> {
        check_setbacks_with_rules(
            &Plot {
                length_m: request.plot_l,
                width_m: request.plot_w,
            },
            &Setbacks {
                front_m: request.front,
                rear_m: request.rear,
                side_m: request.side,
            },
            request.rules_json_path.as_deref().map(Path::new),
        )
        .map(Json)
        .map_err(|error| error.message)
    }

    #[tool(
        name = "calc_seismic_base_shear",
        description = "Calculate preliminary IS 1893 horizontal acceleration and base shear."
    )]
    pub async fn calc_seismic_base_shear(
        &self,
        Parameters(request): Parameters<CalculateSeismicBaseShearRequest>,
    ) -> Result<Json<SeismicResult>, String> {
        calculate_seismic_base_shear(SeismicParameters {
            zone_factor_z: request.z,
            importance_factor_i: request.i,
            response_reduction_r: request.r,
            spectral_ratio_sa_g: request.sa_g,
            seismic_weight_kn: request.weight_kn,
        })
        .map(Json)
        .map_err(|error| error.message)
    }

    #[tool(
        name = "estimate_boq",
        description = "Estimate preliminary concrete and steel BOQ from ProjectSpec JSON and an SOR CSV file."
    )]
    pub async fn estimate_boq(
        &self,
        Parameters(request): Parameters<EstimateBoqRequest>,
    ) -> Result<Json<BoqEstimate>, String> {
        let spec: ProjectSpec = serde_json::from_str(&request.spec_json)
            .map_err(|error| format!("invalid spec_json: {error}"))?;
        let rates =
            load_sor_rates(Path::new(&request.sor_csv_path)).map_err(|error| error.message)?;
        for (name, value) in [
            ("beam_width_m", request.beam_width_m),
            ("beam_depth_m", request.beam_depth_m),
            ("slab_thickness_m", request.slab_thickness_m),
            ("plan_area_m2", request.plan_area_m2),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(format!("{name} must be a finite number greater than zero"));
            }
        }
        for (name, value) in [
            ("column_steel_kg_per_m3", request.column_steel_kg_per_m3),
            ("beam_steel_kg_per_m3", request.beam_steel_kg_per_m3),
            ("slab_steel_kg_per_m3", request.slab_steel_kg_per_m3),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name} must be explicit and finite/non-negative"));
            }
        }
        let beam_volume_m3 = calculate_beam_volume_m3(
            &spec.beam_lengths_m,
            request.beam_width_m,
            request.beam_depth_m,
        )
        .map_err(|error| error.message)?;
        let slab_volume_m3 =
            calculate_slab_volume_m3(request.slab_thickness_m, request.plan_area_m2)
                .map_err(|error| error.message)?;
        calculate_boq(
            &spec,
            &BoqInputs {
                beam_volume_m3,
                slab_volume_m3,
                column_steel_kg_per_m3: request.column_steel_kg_per_m3,
                beam_steel_kg_per_m3: request.beam_steel_kg_per_m3,
                slab_steel_kg_per_m3: request.slab_steel_kg_per_m3,
            },
            &rates,
        )
        .map(Json)
        .map_err(|error| error.message)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for AecCoreServer {}

#[cfg(test)]
mod tests {
    use super::AecCoreServer;

    #[test]
    fn registers_the_four_phase_tools() {
        let server = AecCoreServer::new();
        let tools = server.tool_router.list_all();
        let names = tools
            .iter()
            .map(|tool| tool.name.as_ref())
            .collect::<Vec<_>>();

        assert!(names.contains(&"parse_dxf_layout"));
        assert!(names.contains(&"check_gmda_setbacks"));
        assert!(names.contains(&"calc_seismic_base_shear"));
        assert!(names.contains(&"estimate_boq"));
        assert_eq!(names.len(), 4);
    }
}

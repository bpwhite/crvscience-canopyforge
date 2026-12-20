// Copyright (C) 2026 CRV Science Network (https://crvscience.com)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://gnu.org>.

#![forbid(unsafe_code)]

pub mod agents;
pub mod allometry;
pub mod app;
pub mod camera;
pub mod ecology;
pub mod icon;
pub mod models_3d;
pub mod persistence;
pub mod scorecard;
pub mod strategies;
pub mod wgpu_renderer;

pub use agents::{
    compute_watershed_biodiversity_audit, format_watershed_biodiversity_csv,
    format_watershed_biodiversity_json, SpeciesViabilityRow, WatershedBiodiversityAudit,
};
pub use allometry::{
    compute_sector_allometry, compute_watershed_allometry_audit, format_watershed_allometry_csv,
    format_watershed_allometry_json, EcotypeAllometryRow, OgsiStructuralClass, ReinekeDensityClass,
    SectorAllometryMetrics, WatershedAllometryAudit,
};
pub use ecology::{
    compute_watershed_carbon_audit, compute_watershed_connectivity_audit,
    compute_watershed_hydrology_audit, format_watershed_carbon_csv,
    format_watershed_connectivity_csv, format_watershed_connectivity_json,
    format_watershed_hydrology_csv, format_watershed_hydrology_json, EcotypeCarbonSummary,
    WatershedCarbonAudit, WatershedConnectivityAudit, WatershedHydrologyAudit,
};
pub use scorecard::{
    evaluate_century_restoration_scorecard, export_century_scorecard_files,
    format_century_scorecard_csv, CenturyRestorationScorecard, ScenarioPresetKind,
    WatershedScenarioResult,
};
pub use strategies::{
    compute_sector_byram_and_crown, compute_watershed_fire_roi_audit,
    format_watershed_fire_roi_csv, format_watershed_fire_roi_json, ActionRoiRow, FireRegimeClass,
    WatershedFireRoiAudit,
};

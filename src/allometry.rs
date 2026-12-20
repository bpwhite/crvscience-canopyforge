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

//! Pacific Northwest Conifer Stand Allometry, Reineke (1933) Stand Density Index (SDI),
//! NWFP Old-Growth Structural Index (OGSI; Spies & Franklin 1988 / Davis et al. 2015),
//! Deadwood Snag/CWD Recruitment, and Natural Capital Ecosystem Services Valuation.

use crate::ecology::{
    compute_watershed_carbon_audit, compute_watershed_hydrology_audit, ClimateRegime, Ecotype,
    TileState,
};
use crate::strategies::compute_watershed_fire_roi_audit;
use serde::{Deserialize, Serialize};

/// PNW Coastal Douglas-fir maximum Stand Density Index (Drew & Flewelling 1979; trees/ha at 25.4 cm QMD).
pub const PNW_DOUGLAS_FIR_SDI_MAX: f64 = 1470.0;
const FEDERAL_SCC_USD_PER_TCO2E: f64 = 51.0;
const EPA_2023_SCC_USD_PER_TCO2E: f64 = 190.0;
const BASELINE_ANNUAL_STEWARDSHIP_GRANT_USD: f64 = 140_000.0;
const REAL_DISCOUNT_RATE: f64 = 0.03;
const NPV_HORIZON_YEARS: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReinekeDensityClass {
    UnderstockedEarlySeral,
    OptimalGrowth,
    SelfThinningZone,
    OverstockedImminentMortality,
}

impl ReinekeDensityClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::UnderstockedEarlySeral => "Understocked / Early Seral (RD < 0.25)",
            Self::OptimalGrowth => "Optimal Growth (0.25 <= RD < 0.55)",
            Self::SelfThinningZone => "Self-Thinning Competition (0.55 <= RD < 0.70)",
            Self::OverstockedImminentMortality => "Overstocked / Imminent Mortality (RD >= 0.70)",
        }
    }

    pub fn from_relative_density(rd: f64) -> Self {
        if rd >= 0.70 {
            Self::OverstockedImminentMortality
        } else if rd >= 0.55 {
            Self::SelfThinningZone
        } else if rd >= 0.25 {
            Self::OptimalGrowth
        } else {
            Self::UnderstockedEarlySeral
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OgsiStructuralClass {
    OldGrowth,
    MatureMultiLayer,
    MidSeralClosed,
    EarlyOrDegraded,
}

impl OgsiStructuralClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::OldGrowth => "Old-Growth Structure (OGSI >= 80)",
            Self::MatureMultiLayer => "Mature Multi-Layer (50 <= OGSI < 80)",
            Self::MidSeralClosed => "Mid-Seral / Stem-Exclusion (25 <= OGSI < 50)",
            Self::EarlyOrDegraded => "Early Seral / Degraded (OGSI < 25)",
        }
    }

    pub fn from_ogsi(ogsi: f64) -> Self {
        if ogsi >= 80.0 {
            Self::OldGrowth
        } else if ogsi >= 50.0 {
            Self::MatureMultiLayer
        } else if ogsi >= 25.0 {
            Self::MidSeralClosed
        } else {
            Self::EarlyOrDegraded
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectorAllometryMetrics {
    pub qmd_cm: f64,
    pub basal_area_m2_ha: f64,
    pub trees_per_ha: f64,
    pub reineke_sdi: f64,
    pub relative_density: f64,
    pub density_class: ReinekeDensityClass,
    pub large_live_trees_per_ha: f64,
    pub large_snags_per_ha: f64,
    pub cwd_volume_m3_ha: f64,
    pub canopy_vertical_ddi: f64,
    pub ogsi_score: f64,
    pub ogsi_class: OgsiStructuralClass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcotypeAllometryRow {
    pub ecotype_code: String,
    pub ecotype_label: String,
    pub area_ha: usize,
    pub mean_qmd_cm: f64,
    pub mean_basal_area_m2_ha: f64,
    pub mean_trees_per_ha: f64,
    pub mean_reineke_sdi: f64,
    pub mean_relative_density: f64,
    pub mean_ogsi_score: f64,
    pub mean_large_snags_per_ha: f64,
    pub mean_cwd_volume_m3_ha: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatershedAllometryAudit {
    pub schema_version: String,
    pub total_area_ha: usize,
    pub mean_qmd_cm: f64,
    pub mean_basal_area_m2_ha: f64,
    pub mean_trees_per_ha: f64,
    pub mean_reineke_sdi: f64,
    pub mean_relative_density: f64,
    pub overstocked_sectors: usize,
    pub self_thinning_sectors: usize,
    pub mean_ogsi_score: f64,
    pub ogsi_old_growth_sectors: usize,
    pub ogsi_mature_sectors: usize,
    pub mean_large_live_trees_per_ha: f64,
    pub mean_large_snags_per_ha: f64,
    pub total_cwd_volume_m3: f64,
    pub carbon_stock_value_fed51_usd: f64,
    pub carbon_stock_value_epa190_usd: f64,
    pub annual_avoided_wildfire_liability_usd: f64,
    pub annual_watershed_fishery_services_usd: f64,
    pub annual_ecosystem_services_total_usd: f64,
    pub ecosystem_services_npv_50yr_usd: f64,
    pub annual_stewardship_bcr: f64,
    pub watershed_structural_grade: String,
    pub by_ecotype: Vec<EcotypeAllometryRow>,
}

/// Computes PNW biometric stand allometry, Reineke (1933) Stand Density Index (SDI),
/// and NWFP Old-Growth Structural Index (OGSI, 0–100) for a single 1-hectare sector.
pub fn compute_sector_allometry(tile: &TileState) -> SectorAllometryMetrics {
    let og = f64::from(tile.old_growth_maturity.clamp(0.0, 1.0));
    let bio = f64::from(tile.canopy_biomass.clamp(0.0, 1.0));
    let under = f64::from(tile.native_understory.clamp(0.0, 1.0));
    let lad = f64::from(tile.ladder_fuels.clamp(0.0, 1.0));
    let snag = f64::from(tile.snag_cavity_density.clamp(0.0, 1.0));
    let myco = f64::from(tile.mycorrhizal_index.clamp(0.0, 1.0));
    let bda = f64::from(tile.bda_lwd_level.clamp(0.0, 1.0));
    let inv = f64::from(tile.invasive_cover.clamp(0.0, 1.0));

    // Quadratic Mean Diameter (cm) and Basal Area (m^2/ha) calibrated to FIA Coast Range stands:
    // Old-growth Douglas-fir/hemlock reaches 65-105 cm QMD, 65-95 m^2/ha BA, 120-260 TPH;
    // Overstocked 45-yr second-growth plantations pack 800-1450 TPH at 20-32 cm QMD (RD >= 0.70).
    let (base_qmd, base_ba, dense_stem_boost) = match tile.ecotype {
        Ecotype::OldGrowthCore => (42.0 + 58.0 * og, 34.0 + 56.0 * bio, 0.0),
        Ecotype::DenseSecondGrowth => (
            18.0 + 28.0 * og + 10.0 * (1.0 - lad),
            24.0 + 48.0 * bio + 14.0 * lad,
            260.0 * lad * (1.0 - 0.5 * og),
        ),
        Ecotype::RiparianSalmonCreek => (26.0 + 42.0 * og, 20.0 + 42.0 * bio, 0.0),
        Ecotype::DegradedClearcutEdge => (8.0 + 34.0 * og, 4.0 + 34.0 * bio, 60.0 * lad),
        Ecotype::UplandMeadowRidge => (14.0 + 30.0 * og, 8.0 + 28.0 * bio, 35.0 * lad),
    };

    let qmd_cm = base_qmd.clamp(6.0, 125.0);
    let ba_m2_ha = (base_ba * (1.0 - 0.25 * inv)).clamp(1.0, 110.0);
    // Exact geometric relation: BA = TPH * (pi / 4) * (QMD / 100)^2
    let stem_area_m2 = std::f64::consts::FRAC_PI_4 * (qmd_cm / 100.0).powi(2);
    let tph_from_ba = ba_m2_ha / stem_area_m2.max(1e-4);
    let trees_per_ha = (tph_from_ba + dense_stem_boost).clamp(15.0, 2600.0);

    // Reineke (1933) SDI = TPH * (QMD / 25.4)^1.605
    let reineke_sdi = trees_per_ha * (qmd_cm / 25.4).powf(1.605);
    let relative_density = (reineke_sdi / PNW_DOUGLAS_FIR_SDI_MAX).clamp(0.0, 1.35);
    let density_class = ReinekeDensityClass::from_relative_density(relative_density);

    // NWFP OGSI 4 structural attributes (Davis et al. 2015):
    // 1. Large live conifers (>= 100 cm DBH) per ha (old-growth benchmark ~ 20-35/ha)
    let large_live_tph = if qmd_cm >= 32.0 {
        (34.0 * og.powf(1.35) * (0.45 + 0.55 * bio)).clamp(0.0, 45.0)
    } else {
        (4.0 * og * bio).clamp(0.0, 8.0)
    };
    let s_live = (large_live_tph / 24.0).clamp(0.0, 1.0);

    // 2. Large snags (>= 50 cm DBH) per ha (old-growth benchmark ~ 12-18/ha)
    let large_snags_ha = (18.0 * snag * (0.35 + 0.65 * og.max(0.25))).clamp(0.0, 28.0);
    let s_snag = (large_snags_ha / 12.0).clamp(0.0, 1.0);

    // 3. Coarse Woody Debris / nurse logs volume (m^3/ha; PNW old-growth benchmark ~ 220-400 m^3/ha)
    let cwd_m3_ha = (280.0 * (0.48 * og + 0.28 * myco + 0.24 * snag)
        + if tile.ecotype == Ecotype::RiparianSalmonCreek {
            110.0 * bda
        } else {
            0.0
        })
    .clamp(5.0, 460.0);
    let s_cwd = (cwd_m3_ha / 240.0).clamp(0.0, 1.0);

    // 4. Diameter Diversity Index / Multi-layer vertical canopy complexity (0..10 scale)
    let ddi = (10.0
        * (0.42 * og + 0.30 * under + 0.18 * bio + 0.10 * (1.0 - inv))
        * (1.0 - 0.25 * (lad - 0.55).max(0.0)))
    .clamp(0.5, 10.0);
    let s_ddi = (ddi / 7.5).clamp(0.0, 1.0);

    // NWFP composite OGSI (0..100)
    let ogsi_score = (100.0 * (0.32 * s_live + 0.24 * s_snag + 0.22 * s_cwd + 0.22 * s_ddi))
        .clamp(0.0, 100.0);
    let ogsi_class = OgsiStructuralClass::from_ogsi(ogsi_score);

    SectorAllometryMetrics {
        qmd_cm,
        basal_area_m2_ha: ba_m2_ha,
        trees_per_ha,
        reineke_sdi,
        relative_density,
        density_class,
        large_live_trees_per_ha: large_live_tph,
        large_snags_per_ha: large_snags_ha,
        cwd_volume_m3_ha: cwd_m3_ha,
        canopy_vertical_ddi: ddi,
        ogsi_score,
        ogsi_class,
    }
}

/// Computes watershed-wide stand allometry, Reineke SDI overcrowding, NWFP OGSI structural class,
/// and coupled carbon/wildfire/watershed natural capital valuation.
pub fn compute_watershed_allometry_audit(
    tiles: &[TileState],
    climate: ClimateRegime,
    day_of_year: f32,
) -> WatershedAllometryAudit {
    let n = tiles.len().max(1);
    let nf = n as f64;
    let mut sum_qmd = 0.0;
    let mut sum_ba = 0.0;
    let mut sum_tph = 0.0;
    let mut sum_sdi = 0.0;
    let mut sum_rd = 0.0;
    let mut sum_ogsi = 0.0;
    let mut sum_live_big = 0.0;
    let mut sum_snags = 0.0;
    let mut sum_cwd = 0.0;
    let mut overstocked_sectors = 0usize;
    let mut self_thinning_sectors = 0usize;
    let mut ogsi_old_growth_sectors = 0usize;
    let mut ogsi_mature_sectors = 0usize;

    let mut per_tile_metrics = Vec::with_capacity(tiles.len());
    for tile in tiles {
        let m = compute_sector_allometry(tile);
        sum_qmd += m.qmd_cm;
        sum_ba += m.basal_area_m2_ha;
        sum_tph += m.trees_per_ha;
        sum_sdi += m.reineke_sdi;
        sum_rd += m.relative_density;
        sum_ogsi += m.ogsi_score;
        sum_live_big += m.large_live_trees_per_ha;
        sum_snags += m.large_snags_per_ha;
        sum_cwd += m.cwd_volume_m3_ha;
        match m.density_class {
            ReinekeDensityClass::OverstockedImminentMortality => overstocked_sectors += 1,
            ReinekeDensityClass::SelfThinningZone => self_thinning_sectors += 1,
            _ => {}
        }
        match m.ogsi_class {
            OgsiStructuralClass::OldGrowth => ogsi_old_growth_sectors += 1,
            OgsiStructuralClass::MatureMultiLayer => ogsi_mature_sectors += 1,
            _ => {}
        }
        per_tile_metrics.push((tile.ecotype, m));
    }

    let mut by_ecotype = Vec::with_capacity(Ecotype::ALL.len());
    for eco in Ecotype::ALL {
        let mut cnt = 0usize;
        let mut e_qmd = 0.0;
        let mut e_ba = 0.0;
        let mut e_tph = 0.0;
        let mut e_sdi = 0.0;
        let mut e_rd = 0.0;
        let mut e_ogsi = 0.0;
        let mut e_snag = 0.0;
        let mut e_cwd = 0.0;
        for (tile_eco, m) in &per_tile_metrics {
            if *tile_eco == eco {
                cnt += 1;
                e_qmd += m.qmd_cm;
                e_ba += m.basal_area_m2_ha;
                e_tph += m.trees_per_ha;
                e_sdi += m.reineke_sdi;
                e_rd += m.relative_density;
                e_ogsi += m.ogsi_score;
                e_snag += m.large_snags_per_ha;
                e_cwd += m.cwd_volume_m3_ha;
            }
        }
        let cf = cnt.max(1) as f64;
        by_ecotype.push(EcotypeAllometryRow {
            ecotype_code: eco.short_code().to_string(),
            ecotype_label: eco.label().to_string(),
            area_ha: cnt,
            mean_qmd_cm: if cnt > 0 { e_qmd / cf } else { 0.0 },
            mean_basal_area_m2_ha: if cnt > 0 { e_ba / cf } else { 0.0 },
            mean_trees_per_ha: if cnt > 0 { e_tph / cf } else { 0.0 },
            mean_reineke_sdi: if cnt > 0 { e_sdi / cf } else { 0.0 },
            mean_relative_density: if cnt > 0 { e_rd / cf } else { 0.0 },
            mean_ogsi_score: if cnt > 0 { e_ogsi / cf } else { 0.0 },
            mean_large_snags_per_ha: if cnt > 0 { e_snag / cf } else { 0.0 },
            mean_cwd_volume_m3_ha: if cnt > 0 { e_cwd / cf } else { 0.0 },
        });
    }

    // Coupled ecosystem services economic valuation
    let carbon = compute_watershed_carbon_audit(tiles);
    let hydro = compute_watershed_hydrology_audit(tiles, climate, day_of_year);
    let fire = compute_watershed_fire_roi_audit(tiles, climate, day_of_year);

    let carbon_fed51 = carbon.total_co2e_tonnes * FEDERAL_SCC_USD_PER_TCO2E;
    let carbon_epa190 = carbon.total_co2e_tonnes * EPA_2023_SCC_USD_PER_TCO2E;

    // Annualized carbon sequestration/stability dividend (1.5% annual permanence value on fire-resilient stock at $51/t)
    let resilient_carbon_t =
        carbon.total_co2e_tonnes * (f64::from(carbon.fire_resilient_carbon_pct) / 100.0);
    let annual_carbon_dividend_usd = resilient_carbon_t * FEDERAL_SCC_USD_PER_TCO2E * 0.015;

    // Avoided wildfire suppression & watershed damage liability:
    // USFS PNW wildfire suppression averages ~$1,850/ha on high-hazard stands; surface-safe sectors avoid crown-fire costs.
    let safe_frac = (1.0 - fire.crown_hazard_pct / 100.0).clamp(0.0, 1.0);
    let annual_avoided_fire_usd = (tiles.len() as f64) * 950.0 * safe_frac;

    // Municipal drinking-water filtration (peak runoff attenuation + BFI) & Oregon Coast Coho thermal refugia value
    let water_filter_usd = (tiles.len() as f64)
        * 320.0
        * (0.5 * f64::from(hydro.baseflow_index)
            + 0.5 * (f64::from(hydro.peak_runoff_attenuation_pct) / 100.0));
    let coho_refugia_usd = 48_000.0 * (f64::from(hydro.cold_water_refugia_pct) / 100.0);
    let annual_watershed_fishery_usd = water_filter_usd + coho_refugia_usd;

    let annual_total_usd =
        annual_carbon_dividend_usd + annual_avoided_fire_usd + annual_watershed_fishery_usd;

    // 50-year annuity present value factor at 3% real discount rate
    let annuity_factor =
        (1.0 - (1.0 + REAL_DISCOUNT_RATE).powi(-(NPV_HORIZON_YEARS as i32))) / REAL_DISCOUNT_RATE;
    let npv_50yr_usd = annual_total_usd * annuity_factor;
    let annual_bcr = annual_total_usd / BASELINE_ANNUAL_STEWARDSHIP_GRANT_USD;

    let mean_ogsi = sum_ogsi / nf;
    let grade = if mean_ogsi >= 68.0 && overstocked_sectors <= 16 {
        "Tier A — Late-Successional Resilient Old-Growth Mosaic"
    } else if mean_ogsi >= 48.0 && overstocked_sectors <= 48 {
        "Tier B — Maturing Multi-Layer Restoration Corridor"
    } else if mean_ogsi >= 30.0 {
        "Tier C — Transitional Stem-Exclusion / Thinning Needed"
    } else {
        "Tier D — Degraded / High Overstocking Structural Deficit"
    };

    WatershedAllometryAudit {
        schema_version: "canopyforge.allometry_ogsi.v1".to_string(),
        total_area_ha: tiles.len(),
        mean_qmd_cm: sum_qmd / nf,
        mean_basal_area_m2_ha: sum_ba / nf,
        mean_trees_per_ha: sum_tph / nf,
        mean_reineke_sdi: sum_sdi / nf,
        mean_relative_density: sum_rd / nf,
        overstocked_sectors,
        self_thinning_sectors,
        mean_ogsi_score: mean_ogsi,
        ogsi_old_growth_sectors,
        ogsi_mature_sectors,
        mean_large_live_trees_per_ha: sum_live_big / nf,
        mean_large_snags_per_ha: sum_snags / nf,
        total_cwd_volume_m3: sum_cwd,
        carbon_stock_value_fed51_usd: carbon_fed51,
        carbon_stock_value_epa190_usd: carbon_epa190,
        annual_avoided_wildfire_liability_usd: annual_avoided_fire_usd,
        annual_watershed_fishery_services_usd: annual_watershed_fishery_usd,
        annual_ecosystem_services_total_usd: annual_total_usd,
        ecosystem_services_npv_50yr_usd: npv_50yr_usd,
        annual_stewardship_bcr: annual_bcr,
        watershed_structural_grade: grade.to_string(),
        by_ecotype,
    }
}

pub fn format_watershed_allometry_csv(audit: &WatershedAllometryAudit) -> String {
    let mut out = String::from(
        "ecotype_code,ecotype_label,area_ha,mean_qmd_cm,mean_ba_m2_ha,mean_tph,mean_reineke_sdi,mean_rd,mean_ogsi,mean_snags_ha,mean_cwd_m3_ha\n",
    );
    for row in &audit.by_ecotype {
        out.push_str(&format!(
            "{},\"{}\",{},{:.2},{:.2},{:.1},{:.1},{:.3},{:.2},{:.2},{:.1}\n",
            row.ecotype_code,
            row.ecotype_label,
            row.area_ha,
            row.mean_qmd_cm,
            row.mean_basal_area_m2_ha,
            row.mean_trees_per_ha,
            row.mean_reineke_sdi,
            row.mean_relative_density,
            row.mean_ogsi_score,
            row.mean_large_snags_per_ha,
            row.mean_cwd_volume_m3_ha
        ));
    }
    out.push_str(&format!(
        "TOTAL,\"Watershed Summary ({})\",{},{:.2},{:.2},{:.1},{:.1},{:.3},{:.2},{:.2},{:.1}\n",
        audit.watershed_structural_grade,
        audit.total_area_ha,
        audit.mean_qmd_cm,
        audit.mean_basal_area_m2_ha,
        audit.mean_trees_per_ha,
        audit.mean_reineke_sdi,
        audit.mean_relative_density,
        audit.mean_ogsi_score,
        audit.mean_large_snags_per_ha,
        audit.total_cwd_volume_m3 / (audit.total_area_ha.max(1) as f64)
    ));
    out
}

pub fn format_watershed_allometry_json(audit: &WatershedAllometryAudit) -> Result<String, String> {
    serde_json::to_string_pretty(audit).map_err(|e| format!("Allometry JSON serialize error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::build_initial_watershed;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn old_growth_exceeds_clearcut_ogsi_and_plantation_shows_higher_reineke_density() {
        let mut rng = ChaCha8Rng::seed_from_u64(2026);
        let tiles = build_initial_watershed(&mut rng);
        let audit = compute_watershed_allometry_audit(&tiles, ClimateRegime::NormalMaritime, 145.0);

        assert_eq!(audit.total_area_ha, 256);
        assert_eq!(audit.by_ecotype.len(), 5);

        let og = audit
            .by_ecotype
            .iter()
            .find(|r| r.ecotype_code == "OGC")
            .expect("OGC row");
        let second = audit
            .by_ecotype
            .iter()
            .find(|r| r.ecotype_code == "2ND")
            .expect("2ND row");
        let clr = audit
            .by_ecotype
            .iter()
            .find(|r| r.ecotype_code == "CLR")
            .expect("CLR row");

        assert!(
            og.mean_ogsi_score > second.mean_ogsi_score && second.mean_ogsi_score > clr.mean_ogsi_score,
            "OGSI ordering OGC ({:.1}) > 2ND ({:.1}) > CLR ({:.1}) expected",
            og.mean_ogsi_score,
            second.mean_ogsi_score,
            clr.mean_ogsi_score
        );
        assert!(
            og.mean_qmd_cm > second.mean_qmd_cm,
            "Old-growth QMD ({:.1} cm) should exceed second-growth ({:.1} cm)",
            og.mean_qmd_cm,
            second.mean_qmd_cm
        );
        assert!(
            second.mean_trees_per_ha > og.mean_trees_per_ha,
            "Dense second-growth TPH ({:.1}) should exceed old-growth TPH ({:.1})",
            second.mean_trees_per_ha,
            og.mean_trees_per_ha
        );
        assert!(audit.carbon_stock_value_epa190_usd > audit.carbon_stock_value_fed51_usd);
        assert!(audit.ecosystem_services_npv_50yr_usd > audit.annual_ecosystem_services_total_usd * 20.0);
        assert!(audit.annual_stewardship_bcr > 0.5);

        let csv = format_watershed_allometry_csv(&audit);
        assert!(csv.starts_with("ecotype_code,ecotype_label,area_ha,"));
        assert!(csv.contains("OGC"));
        assert!(csv.contains("TOTAL"));

        let json = format_watershed_allometry_json(&audit).expect("valid allometry json");
        assert!(json.contains("canopyforge.allometry_ogsi.v1"));
        assert!(json.contains("mean_reineke_sdi"));
    }

    #[test]
    fn thinning_ladder_fuels_reduces_reineke_relative_density() {
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let tiles = build_initial_watershed(&mut rng);
        let dense = tiles
            .iter()
            .find(|t| t.ecotype == Ecotype::DenseSecondGrowth)
            .expect("dense second-growth tile")
            .clone();
        let before = compute_sector_allometry(&dense);
        let mut thinned = dense;
        thinned.ladder_fuels = (thinned.ladder_fuels * 0.25).clamp(0.0, 1.0);
        thinned.canopy_biomass = (thinned.canopy_biomass * 0.85).clamp(0.0, 1.0);
        let after = compute_sector_allometry(&thinned);
        assert!(
            after.relative_density < before.relative_density,
            "Thinning should reduce Reineke RD from {:.3} to {:.3}",
            before.relative_density,
            after.relative_density
        );
    }
}

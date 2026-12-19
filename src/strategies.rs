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

use crate::ecology::{compute_current_vpd_kpa, ClimateRegime, Ecotype, Season, TileState};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RemediationAction {
    ThinningFromBelow,
    PrescribedUnderburn,
    InvasiveRemoval,
    InstallBdaAndLwd,
    NativeMycorrhizalPlanting,
    LegacySnagAndOwlCavity,
    FirebreakAndMoisten,
}

impl RemediationAction {
    pub const ALL_STRATEGIES: [Self; 6] = [
        Self::ThinningFromBelow,
        Self::PrescribedUnderburn,
        Self::InvasiveRemoval,
        Self::InstallBdaAndLwd,
        Self::NativeMycorrhizalPlanting,
        Self::LegacySnagAndOwlCavity,
    ];

    pub const ALL_MANUAL: [Self; 7] = [
        Self::ThinningFromBelow,
        Self::PrescribedUnderburn,
        Self::InvasiveRemoval,
        Self::InstallBdaAndLwd,
        Self::NativeMycorrhizalPlanting,
        Self::LegacySnagAndOwlCavity,
        Self::FirebreakAndMoisten,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ThinningFromBelow => "Variable-Density Thinning from Below",
            Self::PrescribedUnderburn => "Cultural & Prescribed Underburn",
            Self::InvasiveRemoval => "Invasive Grubbing & Ivy Ringing",
            Self::InstallBdaAndLwd => "Beaver Dam Analogues (BDA) & LWD",
            Self::NativeMycorrhizalPlanting => "Multi-Cohort Replant & Mycorrhizae",
            Self::LegacySnagAndOwlCavity => "Legacy Snag & Owl/Murrelet Cavities",
            Self::FirebreakAndMoisten => "Emergency Fuelbreak & Foliar Wetting",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::ThinningFromBelow => "Crosscut Thinning",
            Self::PrescribedUnderburn => "Prescribed Burn",
            Self::InvasiveRemoval => "Remove Invasives",
            Self::InstallBdaAndLwd => "BDA & Large Wood",
            Self::NativeMycorrhizalPlanting => "Native Underplant",
            Self::LegacySnagAndOwlCavity => "Snag & Owl Dens",
            Self::FirebreakAndMoisten => "Suppress / Wet",
        }
    }

    pub fn cost_per_tile(self) -> f64 {
        match self {
            Self::ThinningFromBelow => 2_400.0,
            Self::PrescribedUnderburn => 1_800.0,
            Self::InvasiveRemoval => 2_100.0,
            Self::InstallBdaAndLwd => 3_200.0,
            Self::NativeMycorrhizalPlanting => 2_600.0,
            Self::LegacySnagAndOwlCavity => 2_900.0,
            Self::FirebreakAndMoisten => 1_500.0,
        }
    }
}

/// Core Non-Punitive Ecological Invariant:
/// Remediation strategies and manual interventions NEVER "fail" or cause ecological harm.
/// Depending on ecotype and local site condition, they yield either `EffectiveSuccess`
/// or `NoEffectNeutral` with clear scientific rationale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CompatibilityOutcome {
    EffectiveSuccess {
        summary: String,
        ecological_gain: f32,
    },
    NoEffectNeutral {
        reason: String,
    },
}

impl CompatibilityOutcome {
    pub fn is_effective(&self) -> bool {
        matches!(self, Self::EffectiveSuccess { .. })
    }
}

pub fn evaluate_and_apply_action(
    action: RemediationAction,
    tile: &mut TileState,
    season: Season,
    current_vpd_kpa: f32,
    dry_run_only: bool,
) -> CompatibilityOutcome {
    match action {
        RemediationAction::ThinningFromBelow => {
            if matches!(
                tile.ecotype,
                Ecotype::RiparianSalmonCreek | Ecotype::DegradedClearcutEdge
            ) {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: format!(
                        "No overstocked conifer ladder fuels in {} — zero ecological harm.",
                        tile.ecotype.label()
                    ),
                };
            }
            if tile.ladder_fuels <= 0.20 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Stand already has open variable-density spacing and low ladder fuels."
                        .to_string(),
                };
            }
            let delta = (tile.ladder_fuels - 0.16).min(0.34);
            if !dry_run_only {
                tile.ladder_fuels = (tile.ladder_fuels - delta).max(0.12);
                tile.old_growth_maturity = (tile.old_growth_maturity + 0.045).min(1.0);
                tile.native_understory = (tile.native_understory + 0.05).min(1.0);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Crosscut sawyers removed small ladder-fuel stems, accelerating large conifer crown release."
                        .to_string(),
                ecological_gain: delta,
            }
        }
        RemediationAction::PrescribedUnderburn => {
            if tile.ecotype == Ecotype::RiparianSalmonCreek {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Wetted salmonid creek channel does not carry surface underburns."
                        .to_string(),
                };
            }
            if tile.active_fire_intensity > 0.05 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Active wildfire already burning here — use Fuelbreak & Foliar Wetting."
                        .to_string(),
                };
            }
            if current_vpd_kpa > 2.65 && season == Season::Summer {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason:
                        "Burn window paused due to high summer VPD (>2.65 kPa) — crew safely holds ignition."
                            .to_string(),
                };
            }
            if tile.ladder_fuels <= 0.18 && tile.scotch_broom_cover <= 0.05 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Fine surface litter is already low — stand needs no underburn right now."
                        .to_string(),
                };
            }
            let fuel_drop = (tile.ladder_fuels - 0.12).max(0.0).min(0.28);
            let broom_drop = tile.scotch_broom_cover.min(0.22);
            if !dry_run_only {
                tile.ladder_fuels = (tile.ladder_fuels - fuel_drop).max(0.10);
                tile.scotch_broom_cover = (tile.scotch_broom_cover - broom_drop).max(0.0);
                tile.sync_invasive_total();
                tile.native_understory = (tile.native_understory + 0.075).min(1.0);
                tile.mycorrhizal_index = (tile.mycorrhizal_index + 0.03).min(1.0);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Low-intensity planned underburn consumed surface litter & broom seeds, stimulating native herbs."
                        .to_string(),
                ecological_gain: fuel_drop + broom_drop + 0.06,
            }
        }
        RemediationAction::InvasiveRemoval => {
            if tile.invasive_cover < 0.03 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason:
                        "Understory already clean (<3% invasive cover) — native sword ferns & salal intact."
                            .to_string(),
                };
            }
            let removed = tile.invasive_cover.min(0.42);
            if !dry_run_only {
                tile.blackberry_cover = (tile.blackberry_cover - 0.28).max(0.0);
                tile.scotch_broom_cover = (tile.scotch_broom_cover - 0.28).max(0.0);
                tile.english_ivy_cover = (tile.english_ivy_cover - 0.32).max(0.0);
                tile.sync_invasive_total();
                tile.native_understory = (tile.native_understory + 0.08).min(1.0);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Grubbed blackberry/broom root crowns and survival-ringed English ivy off conifer trunks."
                        .to_string(),
                ecological_gain: removed,
            }
        }
        RemediationAction::InstallBdaAndLwd => {
            if tile.ecotype != Ecotype::RiparianSalmonCreek {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: format!(
                        "Beaver Dam Analogues & instream LWD require an active stream channel (no effect on {})." ,
                        tile.ecotype.label()
                    ),
                };
            }
            if tile.bda_lwd_level >= 0.94 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason:
                        "Stream reach already features deep cold beaver pools and complex root-wad LWD."
                            .to_string(),
                };
            }
            let gain = (1.0 - tile.bda_lwd_level).min(0.36);
            if !dry_run_only {
                tile.bda_lwd_level = (tile.bda_lwd_level + gain).min(1.0);
                tile.soil_moisture = (tile.soil_moisture + 0.18).min(0.98);
                tile.native_understory = (tile.native_understory + 0.07).min(1.0);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Installed woven willow BDA & root-wad LWD — cold pool formed, raising hyporheic water table for Coho."
                        .to_string(),
                ecological_gain: gain,
            }
        }
        RemediationAction::NativeMycorrhizalPlanting => {
            if tile.ecotype == Ecotype::RiparianSalmonCreek && tile.bda_lwd_level > 0.65 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Deep open beaver pond channel cannot be planted with upland conifer seedlings."
                        .to_string(),
                };
            }
            if tile.canopy_biomass > 0.90 && tile.native_understory > 0.88 && tile.mycorrhizal_index > 0.88 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Old-growth multi-cohort canopy and sword-fern/mycorrhizal mat already at carrying capacity."
                        .to_string(),
                };
            }
            let gain = ((1.0 - tile.native_understory) * 0.35 + (1.0 - tile.mycorrhizal_index) * 0.25)
                .clamp(0.08, 0.38);
            if !dry_run_only {
                tile.canopy_biomass = (tile.canopy_biomass + 0.11).min(1.0);
                tile.native_understory = (tile.native_understory + 0.15).min(1.0);
                tile.mycorrhizal_index = (tile.mycorrhizal_index + 0.18).min(1.0);
                tile.old_growth_maturity = (tile.old_growth_maturity + 0.05).min(1.0);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Underplanted Western redcedar, hemlock & sword fern with hypogeous mycorrhizal inoculum."
                        .to_string(),
                ecological_gain: gain,
            }
        }
        RemediationAction::LegacySnagAndOwlCavity => {
            if !matches!(
                tile.ecotype,
                Ecotype::OldGrowthCore | Ecotype::DenseSecondGrowth | Ecotype::UplandMeadowRidge
            ) || tile.canopy_biomass < 0.38
            {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason:
                        "Supplementary owl/murrelet platforms & flying-squirrel dens require mature tree boles (>38% canopy)."
                            .to_string(),
                };
            }
            if tile.snag_cavity_density >= 0.92 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Stand already has abundant legacy snags, mossy limb platforms & den cavities."
                        .to_string(),
                };
            }
            let gain = (1.0 - tile.snag_cavity_density).min(0.32);
            if !dry_run_only {
                tile.snag_cavity_density = (tile.snag_cavity_density + gain).min(1.0);
                tile.old_growth_maturity = (tile.old_growth_maturity + 0.06).min(1.0);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary:
                    "Installed supplementary flying-squirrel dens & protected mossy Spotted Owl / Murrelet nest platforms."
                        .to_string(),
                ecological_gain: gain,
            }
        }
        RemediationAction::FirebreakAndMoisten => {
            if tile.active_fire_intensity <= 0.01 && tile.burn_risk < 0.22 {
                return CompatibilityOutcome::NoEffectNeutral {
                    reason: "Tile is already cool and moist with minimal burn risk — no suppression needed."
                        .to_string(),
                };
            }
            let had_fire = tile.active_fire_intensity;
            if !dry_run_only {
                tile.active_fire_intensity = (tile.active_fire_intensity - 0.72).max(0.0);
                tile.fire_retardant_wetness = (tile.fire_retardant_wetness + 0.65).min(1.0);
                tile.soil_moisture = (tile.soil_moisture + 0.14).min(0.95);
                tile.recompute_burn_risk(current_vpd_kpa);
            }
            CompatibilityOutcome::EffectiveSuccess {
                summary: if had_fire > 0.02 {
                    "Quenched active flames and established a shaded wet fuelbreak line.".to_string()
                } else {
                    "Pre-wetted fine fuels and cleared a shaded fuelbreak buffer.".to_string()
                },
                ecological_gain: 0.30 + had_fire * 0.5,
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyRule {
    pub action: RemediationAction,
    pub enabled: bool,
    /// Relative budget share weight (0.0..=1.0)
    pub weight: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyPortfolio {
    pub rules: Vec<StrategyRule>,
    /// Reserve fraction of annual budget kept for manual interventions / fire response (0.0..=0.80)
    pub manual_emergency_reserve_ratio: f32,
}

impl Default for StrategyPortfolio {
    fn default() -> Self {
        Self {
            rules: vec![
                StrategyRule {
                    action: RemediationAction::ThinningFromBelow,
                    enabled: true,
                    weight: 0.75,
                },
                StrategyRule {
                    action: RemediationAction::PrescribedUnderburn,
                    enabled: false,
                    weight: 0.45,
                },
                StrategyRule {
                    action: RemediationAction::InvasiveRemoval,
                    enabled: true,
                    weight: 0.85,
                },
                StrategyRule {
                    action: RemediationAction::InstallBdaAndLwd,
                    enabled: true,
                    weight: 0.80,
                },
                StrategyRule {
                    action: RemediationAction::NativeMycorrhizalPlanting,
                    enabled: true,
                    weight: 0.65,
                },
                StrategyRule {
                    action: RemediationAction::LegacySnagAndOwlCavity,
                    enabled: true,
                    weight: 0.55,
                },
            ],
            manual_emergency_reserve_ratio: 0.20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnualAuditRecord {
    pub year: u32,
    pub ecological_recovery_index: f32,
    pub wildlife_recovery_score: f32,
    pub mean_burn_risk: f32,
    pub mean_invasive_cover: f32,
    pub awarded_next_budget: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetLedger {
    pub current_year: u32,
    pub annual_grant: f64,
    pub remaining_budget: f64,
    pub spent_automated_this_year: f64,
    pub spent_manual_this_year: f64,
    pub history: Vec<AnnualAuditRecord>,
}

impl Default for BudgetLedger {
    fn default() -> Self {
        Self {
            current_year: 1,
            annual_grant: 140_000.0,
            remaining_budget: 140_000.0,
            spent_automated_this_year: 0.0,
            spent_manual_this_year: 0.0,
            history: Vec::new(),
        }
    }
}

impl BudgetLedger {
    /// Success = Higher Budget Next Year:
    /// Base watershed grant ($120,000) scales positively with Ecological Recovery Index (0..100),
    /// Wildlife Trophic Recovery Score (0..100), Fire Refugia Integrity, and up to 25% rollover.
    pub fn close_year_and_award_next_budget(
        &mut self,
        eri: f32,
        wildlife_score: f32,
        mean_burn_risk: f32,
        mean_invasive_cover: f32,
    ) -> AnnualAuditRecord {
        let base_grant = 120_000.0;
        let eri_bonus = (eri.clamp(0.0, 100.0) as f64) * 2_650.0;
        let wildlife_bonus = (wildlife_score.clamp(0.0, 100.0) as f64) * 980.0;
        let refugia_bonus = ((1.0 - mean_burn_risk.clamp(0.0, 1.0)) as f64) * 28_000.0;
        let rollover = (self.remaining_budget * 0.25).clamp(0.0, 45_000.0);

        let next_budget =
            ((base_grant + eri_bonus + wildlife_bonus + refugia_bonus + rollover) / 100.0).round()
                * 100.0;

        let record = AnnualAuditRecord {
            year: self.current_year,
            ecological_recovery_index: eri,
            wildlife_recovery_score: wildlife_score,
            mean_burn_risk,
            mean_invasive_cover,
            awarded_next_budget: next_budget,
        };
        self.history.push(record.clone());
        self.current_year += 1;
        self.annual_grant = next_budget;
        self.remaining_budget = next_budget;
        self.spent_automated_this_year = 0.0;
        self.spent_manual_this_year = 0.0;
        record
    }
}

/// Van Wagner (1977) crown-fire transition regime classification for a watershed sector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FireRegimeClass {
    SurfaceSafe,
    PassiveTorching,
    ActiveCrown,
}

impl FireRegimeClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::SurfaceSafe => "Surface-Safe",
            Self::PassiveTorching => "Passive Torching",
            Self::ActiveCrown => "Active Crown",
        }
    }
}

/// Evaluates Byram (1959) fireline intensity `I_B` (`kW/m`), flame length `L_f` (`m`),
/// Van Wagner (1977) crown-fire initiation threshold `I_0` (`kW/m`), and crown regime
/// for a single PNW watershed sector at the given VPD (`kPa`).
pub fn compute_sector_byram_and_crown(
    tile: &TileState,
    vpd_kpa: f32,
) -> (f64, f64, f64, FireRegimeClass) {
    // Heat yield H = 18,700 kJ/kg for PNW conifer litter & slash (Byram 1959)
    const HEAT_YIELD_KJ_KG: f64 = 18_700.0;
    let moist = f64::from(tile.soil_moisture.clamp(0.05, 1.0));
    let ladder = f64::from(tile.ladder_fuels.clamp(0.0, 1.0));
    let inv = f64::from(tile.invasive_cover.clamp(0.0, 1.0));
    let og = f64::from(tile.old_growth_maturity.clamp(0.0, 1.0));
    let bda = f64::from(tile.bda_lwd_level.clamp(0.0, 1.0));
    let vpd = f64::from(vpd_kpa.clamp(0.15, 4.5));

    // Available surface + ladder fuel load w (kg/m^2), dampened in wetted riparian creek corridors
    let riparian_damp = if tile.ecotype == Ecotype::RiparianSalmonCreek {
        (0.28 - 0.16 * bda).clamp(0.08, 0.30)
    } else {
        1.0
    };
    let w_kg_m2 = (0.35 + 1.85 * ladder + 0.65 * inv) * riparian_damp;

    // Rothermel-calibrated rate of spread r (m/s)
    let dryness = (1.15 - 0.85 * moist).clamp(0.12, 1.10);
    let vpd_drive = (vpd / 1.45).powf(1.25).clamp(0.15, 3.4);
    let r_m_s = (0.014 + 0.085 * ladder + 0.032 * inv) * dryness * vpd_drive * riparian_damp;

    let byram_kw_m = (HEAT_YIELD_KJ_KG * w_kg_m2 * r_m_s).max(0.0);
    let flame_len_m = if byram_kw_m > 0.0 {
        0.0775 * byram_kw_m.powf(0.46)
    } else {
        0.0
    };

    // Van Wagner (1977) crown-fire initiation threshold I_0 = (0.010 * CBH * (460 + 25.9 * M_f))^1.5
    // Canopy base height CBH (m): high in open old-growth (8-16 m), low in ladder-choked plantations (1.2-4 m)
    let cbh_m = (1.5 + 12.5 * og - 6.5 * ladder).clamp(1.0, 16.0);
    // Foliar moisture content M_f (%): ~85% in severe drought to ~135% in moist maritime/BDA zones
    let foliar_moisture_pct = (82.0 + 48.0 * moist + 10.0 * bda).clamp(75.0, 145.0);
    let i0_kw_m = (0.010 * cbh_m * (460.0 + 25.9 * foliar_moisture_pct)).powf(1.5);

    let regime = if byram_kw_m >= i0_kw_m * 1.45 && tile.canopy_biomass >= 0.35 {
        FireRegimeClass::ActiveCrown
    } else if byram_kw_m >= i0_kw_m * 0.75 && tile.canopy_biomass >= 0.25 {
        FireRegimeClass::PassiveTorching
    } else {
        FireRegimeClass::SurfaceSafe
    };
    (byram_kw_m, flame_len_m, i0_kw_m, regime)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRoiRow {
    pub action_name: String,
    pub short_name: String,
    pub cost_per_tile_usd: f64,
    pub eligible_tiles: usize,
    pub neutral_tiles: usize,
    pub total_cost_usd: f64,
    pub total_ecological_gain: f64,
    pub mean_burn_risk_reduction_pct: f64,
    pub total_byram_reduction_kw_m: f64,
    pub crown_sectors_mitigated: usize,
    pub burn_risk_reduction_per_10k: f64,
    pub ecological_gain_per_10k: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatershedFireRoiAudit {
    pub schema_version: String,
    pub climate_regime: String,
    pub season: String,
    pub day_of_year: f32,
    pub current_vpd_kpa: f32,
    pub total_sectors: usize,
    pub mean_byram_intensity_kw_m: f64,
    pub max_byram_intensity_kw_m: f64,
    pub mean_flame_length_m: f64,
    pub mean_crown_threshold_i0_kw_m: f64,
    pub surface_safe_sectors: usize,
    pub passive_torching_sectors: usize,
    pub active_crown_sectors: usize,
    pub crown_hazard_pct: f64,
    pub top_priority_action: String,
    pub top_priority_burn_reduction_per_10k: f64,
    pub action_roi: Vec<ActionRoiRow>,
}

/// Computes watershed-wide Byram (1959) fireline intensity, Van Wagner (1977) crown-fire
/// transition census, and non-punitive Stewardship Action ROI across all 7 remediation tools.
pub fn compute_watershed_fire_roi_audit(
    tiles: &[TileState],
    climate_regime: ClimateRegime,
    day_of_year: f32,
) -> WatershedFireRoiAudit {
    let season = Season::from_day_of_year(day_of_year);
    let vpd = compute_current_vpd_kpa(day_of_year, climate_regime);
    let total_sectors = tiles.len();

    let mut sum_ib = 0.0_f64;
    let mut max_ib = 0.0_f64;
    let mut sum_fl = 0.0_f64;
    let mut sum_i0 = 0.0_f64;
    let mut surface_n = 0_usize;
    let mut passive_n = 0_usize;
    let mut active_n = 0_usize;

    let mut baseline_metrics = Vec::with_capacity(total_sectors);
    for t in tiles {
        let (ib, fl, i0, reg) = compute_sector_byram_and_crown(t, vpd);
        sum_ib += ib;
        if ib > max_ib {
            max_ib = ib;
        }
        sum_fl += fl;
        sum_i0 += i0;
        match reg {
            FireRegimeClass::SurfaceSafe => surface_n += 1,
            FireRegimeClass::PassiveTorching => passive_n += 1,
            FireRegimeClass::ActiveCrown => active_n += 1,
        }
        baseline_metrics.push((ib, reg));
    }

    let denom = total_sectors.max(1) as f64;
    let mut action_roi = Vec::with_capacity(RemediationAction::ALL_MANUAL.len());

    for &action in &RemediationAction::ALL_MANUAL {
        let cost_tile = action.cost_per_tile();
        let mut eligible = 0_usize;
        let mut neutral = 0_usize;
        let mut eco_gain = 0.0_f64;
        let mut burn_red_sum = 0.0_f64;
        let mut byram_red_sum = 0.0_f64;
        let mut crown_mitigated = 0_usize;

        for (idx, t) in tiles.iter().enumerate() {
            let mut probe = t.clone();
            match evaluate_and_apply_action(action, &mut probe, season, vpd, false) {
                CompatibilityOutcome::EffectiveSuccess { ecological_gain, .. } => {
                    eligible += 1;
                    eco_gain += f64::from(ecological_gain.max(0.0));
                    let d_burn = f64::from((t.burn_risk - probe.burn_risk).max(0.0));
                    burn_red_sum += d_burn;
                    let (ib_after, _, _, reg_after) = compute_sector_byram_and_crown(&probe, vpd);
                    let (ib_before, reg_before) = baseline_metrics[idx];
                    byram_red_sum += (ib_before - ib_after).max(0.0);
                    let was_crown = !matches!(reg_before, FireRegimeClass::SurfaceSafe);
                    let now_safe = matches!(reg_after, FireRegimeClass::SurfaceSafe)
                        || (matches!(reg_before, FireRegimeClass::ActiveCrown)
                            && matches!(reg_after, FireRegimeClass::PassiveTorching));
                    if was_crown && now_safe {
                        crown_mitigated += 1;
                    }
                }
                CompatibilityOutcome::NoEffectNeutral { .. } => {
                    neutral += 1;
                }
            }
        }

        let total_cost = (eligible as f64) * cost_tile;
        let mean_burn_red_pct = (burn_red_sum / denom) * 100.0;
        let burn_per_10k = if total_cost > 0.0 {
            (burn_red_sum / total_cost) * 10_000.0
        } else {
            0.0
        };
        let eco_per_10k = if total_cost > 0.0 {
            (eco_gain / total_cost) * 10_000.0
        } else {
            0.0
        };

        action_roi.push(ActionRoiRow {
            action_name: action.label().to_string(),
            short_name: action.short_label().to_string(),
            cost_per_tile_usd: cost_tile,
            eligible_tiles: eligible,
            neutral_tiles: neutral,
            total_cost_usd: total_cost,
            total_ecological_gain: (eco_gain * 1000.0).round() / 1000.0,
            mean_burn_risk_reduction_pct: (mean_burn_red_pct * 1000.0).round() / 1000.0,
            total_byram_reduction_kw_m: (byram_red_sum * 10.0).round() / 10.0,
            crown_sectors_mitigated: crown_mitigated,
            burn_risk_reduction_per_10k: (burn_per_10k * 10_000.0).round() / 10_000.0,
            ecological_gain_per_10k: (eco_per_10k * 10_000.0).round() / 10_000.0,
        });
    }

    action_roi.sort_by(|a, b| {
        b.burn_risk_reduction_per_10k
            .total_cmp(&a.burn_risk_reduction_per_10k)
            .then_with(|| b.ecological_gain_per_10k.total_cmp(&a.ecological_gain_per_10k))
    });

    let (top_action, top_burn_10k) = action_roi
        .first()
        .map(|r| (r.short_name.clone(), r.burn_risk_reduction_per_10k))
        .unwrap_or_else(|| ("None".to_string(), 0.0));

    let crown_hazard_pct = ((passive_n + active_n) as f64 / denom) * 100.0;

    WatershedFireRoiAudit {
        schema_version: "canopyforge-fire-roi-audit/v1".to_string(),
        climate_regime: climate_regime.label().to_string(),
        season: season.label().to_string(),
        day_of_year,
        current_vpd_kpa: (vpd * 1000.0).round() / 1000.0,
        total_sectors,
        mean_byram_intensity_kw_m: ((sum_ib / denom) * 10.0).round() / 10.0,
        max_byram_intensity_kw_m: (max_ib * 10.0).round() / 10.0,
        mean_flame_length_m: ((sum_fl / denom) * 100.0).round() / 100.0,
        mean_crown_threshold_i0_kw_m: ((sum_i0 / denom) * 10.0).round() / 10.0,
        surface_safe_sectors: surface_n,
        passive_torching_sectors: passive_n,
        active_crown_sectors: active_n,
        crown_hazard_pct: (crown_hazard_pct * 100.0).round() / 100.0,
        top_priority_action: top_action,
        top_priority_burn_reduction_per_10k: top_burn_10k,
        action_roi,
    }
}

pub fn format_watershed_fire_roi_json(audit: &WatershedFireRoiAudit) -> Result<String, String> {
    serde_json::to_string_pretty(audit)
        .map_err(|e| format!("Failed serializing fire ROI audit JSON: {e}"))
}

pub fn format_watershed_fire_roi_csv(audit: &WatershedFireRoiAudit) -> String {
    let mut out = String::from(
        "record_type,action_short,action_label,cost_per_tile_usd,eligible_tiles,neutral_tiles,total_cost_usd,total_ecological_gain,mean_burn_risk_reduction_pct,total_byram_reduction_kw_m,crown_sectors_mitigated,burn_risk_reduction_per_10k,ecological_gain_per_10k\n",
    );
    let _ = writeln!(
        out,
        "BASIN_SUMMARY,\"{}\",\"{} | VPD={:.2} kPa | Mean IB={:.1} kW/m | Flame={:.2} m | CrownHazard={:.1}%\",0,{},{},0,{:.3},{:.3},{:.1},{},{:.4},0.0000",
        audit.top_priority_action.replace('"', "\"\""),
        audit.climate_regime.replace('"', "\"\""),
        audit.current_vpd_kpa,
        audit.mean_byram_intensity_kw_m,
        audit.mean_flame_length_m,
        audit.crown_hazard_pct,
        audit.surface_safe_sectors,
        audit.passive_torching_sectors + audit.active_crown_sectors,
        audit.mean_crown_threshold_i0_kw_m,
        audit.crown_hazard_pct,
        audit.max_byram_intensity_kw_m,
        audit.active_crown_sectors,
        audit.top_priority_burn_reduction_per_10k
    );
    for r in &audit.action_roi {
        let _ = writeln!(
            out,
            "ACTION_ROI,\"{}\",\"{}\",{:.0},{},{},{:.0},{:.3},{:.3},{:.1},{},{:.4},{:.4}",
            r.short_name.replace('"', "\"\""),
            r.action_name.replace('"', "\"\""),
            r.cost_per_tile_usd,
            r.eligible_tiles,
            r.neutral_tiles,
            r.total_cost_usd,
            r.total_ecological_gain,
            r.mean_burn_risk_reduction_pct,
            r.total_byram_reduction_kw_m,
            r.crown_sectors_mitigated,
            r.burn_risk_reduction_per_10k,
            r.ecological_gain_per_10k
        );
    }
    out
}

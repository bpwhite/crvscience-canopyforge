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

use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub const GRID_SIZE: usize = 16;
pub const CELL_PITCH: f32 = 3.0;
pub const DAYS_PER_SEASON: f32 = 91.25;
pub const DAYS_PER_YEAR: f32 = 365.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ecotype {
    OldGrowthCore,
    DenseSecondGrowth,
    RiparianSalmonCreek,
    DegradedClearcutEdge,
    UplandMeadowRidge,
}

impl Ecotype {
    pub const ALL: [Self; 5] = [
        Self::OldGrowthCore,
        Self::DenseSecondGrowth,
        Self::RiparianSalmonCreek,
        Self::DegradedClearcutEdge,
        Self::UplandMeadowRidge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OldGrowthCore => "Remnant Old-Growth Core",
            Self::DenseSecondGrowth => "Dense Second-Growth Plantation",
            Self::RiparianSalmonCreek => "Incised Salmonid Creek Corridor",
            Self::DegradedClearcutEdge => "Degraded Clearcut Edge",
            Self::UplandMeadowRidge => "Upland Oak-Conifer Meadow Ridge",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            Self::OldGrowthCore => "OGC",
            Self::DenseSecondGrowth => "2ND",
            Self::RiparianSalmonCreek => "RIP",
            Self::DegradedClearcutEdge => "CLR",
            Self::UplandMeadowRidge => "UPL",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn from_day_of_year(day: f32) -> Self {
        let d = day.rem_euclid(DAYS_PER_YEAR);
        if d < DAYS_PER_SEASON {
            Self::Spring
        } else if d < DAYS_PER_SEASON * 2.0 {
            Self::Summer
        } else if d < DAYS_PER_SEASON * 3.0 {
            Self::Autumn
        } else {
            Self::Winter
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Spring => "Spring (Freshet & Budburst)",
            Self::Summer => "Summer (Dry VPD Window)",
            Self::Autumn => "Autumn (Coho Spawning & Fog)",
            Self::Winter => "Winter (Maritime Rain & Snowpack)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClimateRegime {
    NormalMaritime,
    WarmDrySummer,
    SevereVpdDrought,
    CoolWetLaNina,
}

impl ClimateRegime {
    pub fn label(self) -> &'static str {
        match self {
            Self::NormalMaritime => "Normal Maritime Moisture",
            Self::WarmDrySummer => "Elevated Summer VPD",
            Self::SevereVpdDrought => "Severe Multi-Month VPD Drought",
            Self::CoolWetLaNina => "Cool Wet La Nina Snowpack",
        }
    }

    pub fn peak_summer_vpd_kpa(self) -> f32 {
        match self {
            Self::CoolWetLaNina => 1.35,
            Self::NormalMaritime => 1.95,
            Self::WarmDrySummer => 2.75,
            Self::SevereVpdDrought => 3.65,
        }
    }

    pub fn precipitation_factor(self) -> f32 {
        match self {
            Self::CoolWetLaNina => 1.28,
            Self::NormalMaritime => 1.00,
            Self::WarmDrySummer => 0.76,
            Self::SevereVpdDrought => 0.48,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvasiveDominant {
    None,
    HimalayanBlackberry,
    ScotchBroom,
    EnglishIvy,
}

impl InvasiveDominant {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Minimal / Native Understory",
            Self::HimalayanBlackberry => "Himalayan Blackberry (Rubus armeniacus)",
            Self::ScotchBroom => "Scotch Broom (Cytisus scoparius)",
            Self::EnglishIvy => "Climbing English Ivy (Hedera helix)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileState {
    pub x: usize,
    pub z: usize,
    pub elevation: f32,
    pub ecotype: Ecotype,
    /// Structural old-growth maturity & multi-layered complexity (0.0..=1.0)
    pub old_growth_maturity: f32,
    /// Overstory native conifer & hardwood biomass (0.0..=1.0)
    pub canopy_biomass: f32,
    /// Native understory sword fern, salal, huckleberry & mycorrhizal health (0.0..=1.0)
    pub native_understory: f32,
    /// Small-diameter conifer ladder fuels & surface litter continuity (0.0..=1.0)
    pub ladder_fuels: f32,
    /// Volumetric soil moisture & hyporheic water table support (0.0..=1.0)
    pub soil_moisture: f32,
    /// Combined invasive plant cover fraction (0.0..=1.0)
    pub invasive_cover: f32,
    pub blackberry_cover: f32,
    pub scotch_broom_cover: f32,
    pub english_ivy_cover: f32,
    /// Beaver Dam Analogue (BDA) & Large Woody Debris (LWD) level in riparian tiles (0.0..=1.0)
    pub bda_lwd_level: f32,
    /// Legacy snag cavities & mossy murrelet/owl platform density (0.0..=1.0)
    pub snag_cavity_density: f32,
    /// Mycorrhizal truffle & nurse-log soil inoculation level (0.0..=1.0)
    pub mycorrhizal_index: f32,
    /// Computed real-time crown/stand-replacing burn risk (0.0..=1.0)
    pub burn_risk: f32,
    /// Active wildfire intensity (> 0.0 means tile is currently burning)
    pub active_fire_intensity: f32,
    /// Post-fire char cooldown (decays smoothly as moss and herbs flush)
    pub recent_burn_scar: f32,
    /// Temporary firebreak / foliar moisture wetting buffer
    pub fire_retardant_wetness: f32,
}

impl TileState {
    pub fn dominant_invasive(&self) -> InvasiveDominant {
        if self.invasive_cover < 0.04 {
            return InvasiveDominant::None;
        }
        if self.scotch_broom_cover >= self.blackberry_cover
            && self.scotch_broom_cover >= self.english_ivy_cover
        {
            InvasiveDominant::ScotchBroom
        } else if self.english_ivy_cover >= self.blackberry_cover {
            InvasiveDominant::EnglishIvy
        } else {
            InvasiveDominant::HimalayanBlackberry
        }
    }

    pub fn sync_invasive_total(&mut self) {
        self.blackberry_cover = self.blackberry_cover.clamp(0.0, 1.0);
        self.scotch_broom_cover = self.scotch_broom_cover.clamp(0.0, 1.0);
        self.english_ivy_cover = self.english_ivy_cover.clamp(0.0, 1.0);
        self.invasive_cover =
            (self.blackberry_cover + self.scotch_broom_cover + self.english_ivy_cover)
                .clamp(0.0, 1.0);
    }

    pub fn recompute_burn_risk(&mut self, current_vpd_kpa: f32) {
        if self.ecotype == Ecotype::RiparianSalmonCreek && self.bda_lwd_level > 0.35 {
            // Deep BDA beaver ponds and wetted gravel bars act as persistent fire refugia
            let raw = 0.08 * self.ladder_fuels + 0.12 * self.blackberry_cover
                - 0.35 * self.soil_moisture
                - 0.40 * self.fire_retardant_wetness;
            self.burn_risk = raw.clamp(0.01, 0.25);
            return;
        }
        let vpd_norm = ((current_vpd_kpa - 0.6) / 3.2).clamp(0.0, 1.0);
        // Old-growth closed-canopy microclimate buffers interior VPD and wind drying
        let canopy_refugia = self.old_growth_maturity * 0.28 + self.mycorrhizal_index * 0.08;
        let raw = self.ladder_fuels * 0.44
            + vpd_norm * 0.26
            + self.scotch_broom_cover * 0.34
            + self.blackberry_cover * 0.14
            + self.english_ivy_cover * 0.12
            - self.soil_moisture * 0.38
            - canopy_refugia
            - self.fire_retardant_wetness * 0.55;
        self.burn_risk = raw.clamp(0.02, 0.98);
    }

    pub fn ecological_tile_score(&self) -> f32 {
        let inv_health = 1.0 - self.invasive_cover;
        let fire_resilience = 1.0 - self.burn_risk * 0.75;
        let raw = match self.ecotype {
            Ecotype::OldGrowthCore => {
                self.old_growth_maturity * 0.34
                    + self.native_understory * 0.18
                    + self.snag_cavity_density * 0.18
                    + inv_health * 0.16
                    + fire_resilience * 0.14
            }
            Ecotype::DenseSecondGrowth => {
                self.old_growth_maturity * 0.28
                    + self.native_understory * 0.20
                    + (1.0 - self.ladder_fuels) * 0.22
                    + self.mycorrhizal_index * 0.15
                    + inv_health * 0.15
            }
            Ecotype::RiparianSalmonCreek => {
                self.bda_lwd_level * 0.40
                    + self.soil_moisture * 0.22
                    + self.native_understory * 0.18
                    + inv_health * 0.20
            }
            Ecotype::DegradedClearcutEdge => {
                self.canopy_biomass * 0.28
                    + self.native_understory * 0.22
                    + self.mycorrhizal_index * 0.18
                    + inv_health * 0.32
            }
            Ecotype::UplandMeadowRidge => {
                self.native_understory * 0.30
                    + fire_resilience * 0.26
                    + inv_health * 0.26
                    + self.old_growth_maturity * 0.18
            }
        };
        (raw * 100.0).clamp(0.0, 100.0)
    }

    /// Returns `(live_biomass_mg_ha, deadwood_lwd_mg_ha, soil_mycorrhizal_mg_ha)` carbon pools
    /// calibrated to PNW Coast Range forest carbon stocks (`Mg C/ha`).
    pub fn carbon_pool_breakdown_mg_per_ha(&self) -> (f32, f32, f32) {
        let burn_char_loss = (1.0 - self.recent_burn_scar * 0.25).clamp(0.55, 1.0);
        let live_scale = match self.ecotype {
            Ecotype::OldGrowthCore => 360.0,
            Ecotype::DenseSecondGrowth => 235.0,
            Ecotype::RiparianSalmonCreek => 185.0,
            Ecotype::UplandMeadowRidge => 170.0,
            Ecotype::DegradedClearcutEdge => 145.0,
        };
        let live = (self.canopy_biomass * 0.62 + self.old_growth_maturity * 0.30 + self.native_understory * 0.08)
            * live_scale
            * burn_char_loss;
        let deadwood = (self.snag_cavity_density * 68.0
            + self.bda_lwd_level * 54.0
            + self.old_growth_maturity * 28.0)
            * burn_char_loss;
        let soil = (62.0 + self.mycorrhizal_index * 95.0 + self.soil_moisture * 38.0)
            * (1.0 - self.recent_burn_scar * 0.12);
        (live.max(0.0), deadwood.max(0.0), soil.max(0.0))
    }

    /// Total sector carbon density (`Mg C/ha`) across live vegetation, deadwood/LWD, and forest soil.
    pub fn carbon_stock_mg_per_ha(&self) -> f32 {
        let (live, deadwood, soil) = self.carbon_pool_breakdown_mg_per_ha();
        live + deadwood + soil
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcotypeCarbonSummary {
    pub ecotype_code: String,
    pub ecotype_label: String,
    pub sector_count: usize,
    pub mean_carbon_mg_ha: f32,
    pub total_carbon_mg: f32,
    pub mean_burn_risk: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatershedCarbonAudit {
    pub sector_count: usize,
    pub total_carbon_mg: f32,
    pub total_co2e_tonnes: f64,
    pub mean_carbon_mg_ha: f32,
    pub live_biomass_mg: f32,
    pub deadwood_lwd_mg: f32,
    pub soil_mycorrhizal_mg: f32,
    pub fire_resilient_carbon_mg: f32,
    pub fire_resilient_carbon_pct: f32,
    pub riparian_sector_count: usize,
    pub riparian_refugia_count: usize,
    pub riparian_refugia_pct: f32,
    pub by_ecotype: Vec<EcotypeCarbonSummary>,
}

/// Computes basin-wide carbon pools (`Mg C` and `tCO2e`), fire-resilient carbon fraction
/// (sectors with `burn_risk < 0.35`), and riparian cold-pool refugia coverage (`bda_lwd >= 0.45` &
/// `soil_moisture >= 0.65`).
pub fn compute_watershed_carbon_audit(tiles: &[TileState]) -> WatershedCarbonAudit {
    const CO2_PER_C: f64 = 44.0 / 12.0;
    let mut live_sum = 0.0_f32;
    let mut dead_sum = 0.0_f32;
    let mut soil_sum = 0.0_f32;
    let mut fire_resilient = 0.0_f32;
    let mut riparian_count = 0_usize;
    let mut riparian_refugia = 0_usize;

    for t in tiles {
        let (live, dead, soil) = t.carbon_pool_breakdown_mg_per_ha();
        let total = live + dead + soil;
        live_sum += live;
        dead_sum += dead;
        soil_sum += soil;
        if t.burn_risk < 0.35 {
            fire_resilient += total;
        }
        if t.ecotype == Ecotype::RiparianSalmonCreek {
            riparian_count += 1;
            if t.bda_lwd_level >= 0.45 && t.soil_moisture >= 0.65 {
                riparian_refugia += 1;
            }
        }
    }

    let total_carbon_mg = live_sum + dead_sum + soil_sum;
    let n = tiles.len().max(1) as f32;
    let fire_resilient_carbon_pct = if total_carbon_mg > 0.0 {
        (fire_resilient / total_carbon_mg) * 100.0
    } else {
        0.0
    };
    let riparian_refugia_pct = if riparian_count > 0 {
        (riparian_refugia as f32 / riparian_count as f32) * 100.0
    } else {
        0.0
    };

    let by_ecotype = Ecotype::ALL
        .into_iter()
        .map(|eco| {
            let mut count = 0_usize;
            let mut c_sum = 0.0_f32;
            let mut b_sum = 0.0_f32;
            for t in tiles.iter().filter(|t| t.ecotype == eco) {
                count += 1;
                c_sum += t.carbon_stock_mg_per_ha();
                b_sum += t.burn_risk;
            }
            let denom = count.max(1) as f32;
            EcotypeCarbonSummary {
                ecotype_code: eco.short_code().to_string(),
                ecotype_label: eco.label().to_string(),
                sector_count: count,
                mean_carbon_mg_ha: if count > 0 { c_sum / denom } else { 0.0 },
                total_carbon_mg: c_sum,
                mean_burn_risk: if count > 0 { b_sum / denom } else { 0.0 },
            }
        })
        .collect();

    WatershedCarbonAudit {
        sector_count: tiles.len(),
        total_carbon_mg,
        total_co2e_tonnes: (total_carbon_mg as f64) * CO2_PER_C,
        mean_carbon_mg_ha: total_carbon_mg / n,
        live_biomass_mg: live_sum,
        deadwood_lwd_mg: dead_sum,
        soil_mycorrhizal_mg: soil_sum,
        fire_resilient_carbon_mg: fire_resilient,
        fire_resilient_carbon_pct,
        riparian_sector_count: riparian_count,
        riparian_refugia_count: riparian_refugia,
        riparian_refugia_pct,
        by_ecotype,
    }
}

/// Formats a [`WatershedCarbonAudit`] as an RFC 4180 CSV summary across basin totals and all 5 ecotypes.
pub fn format_watershed_carbon_csv(audit: &WatershedCarbonAudit) -> String {
    let mut out = String::from(
        "row_kind,ecotype_code,ecotype_label,sectors,mean_carbon_mg_ha,total_carbon_mg,total_co2e_tonnes,fire_resilient_pct,riparian_refugia_pct,mean_burn_risk\n",
    );
    out.push_str(&format!(
        "BASIN_TOTAL,ALL,256 ha PNW Watershed,{},{:.2},{:.2},{:.2},{:.2},{:.2},\n",
        audit.sector_count,
        audit.mean_carbon_mg_ha,
        audit.total_carbon_mg,
        audit.total_co2e_tonnes,
        audit.fire_resilient_carbon_pct,
        audit.riparian_refugia_pct
    ));
    for row in &audit.by_ecotype {
        out.push_str(&format!(
            "ECOTYPE,{},\"{}\",{},{:.2},{:.2},{:.2},,,{:.4}\n",
            row.ecotype_code,
            row.ecotype_label.replace('"', "\"\""),
            row.sector_count,
            row.mean_carbon_mg_ha,
            row.total_carbon_mg,
            (row.total_carbon_mg as f64) * (44.0 / 12.0),
            row.mean_burn_risk
        ));
    }
    out
}

/// Landscape-ecology fragmentation, old-growth core connectivity (Jaeger 2000 `m_eff`),
/// and east-west (`-X`) wildfire fuel-continuity percolation audit across the `256 ha` grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatershedConnectivityAudit {
    pub schema_version: String,
    pub total_area_ha: usize,
    pub old_growth_area_ha: usize,
    pub old_growth_patch_count: usize,
    pub largest_old_growth_patch_ha: usize,
    pub largest_patch_index_pct: f32,
    pub effective_mesh_size_ha: f32,
    pub interior_core_ha: usize,
    pub exposed_edge_ha: usize,
    pub edge_to_area_ratio: f32,
    pub high_fuel_area_ha: usize,
    pub high_fuel_cluster_count: usize,
    pub largest_fuel_cluster_ha: usize,
    pub east_west_fire_percolation_span_pct: f32,
    pub riparian_corridor_ha: usize,
    pub riparian_refugia_connected_pct: f32,
}

fn connected_components_4(mask: &[bool]) -> Vec<Vec<(usize, usize)>> {
    let mut visited = vec![false; mask.len()];
    let mut components = Vec::new();
    let mut queue = std::collections::VecDeque::new();

    for z in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let idx = z * GRID_SIZE + x;
            if idx >= mask.len() || !mask[idx] || visited[idx] {
                continue;
            }
            visited[idx] = true;
            queue.clear();
            queue.push_back((x, z));
            let mut comp = Vec::new();
            while let Some((cx, cz)) = queue.pop_front() {
                comp.push((cx, cz));
                const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                for (dx, dz) in DIRS {
                    let nx = cx as isize + dx;
                    let nz = cz as isize + dz;
                    if nx < 0 || nz < 0 || nx >= GRID_SIZE as isize || nz >= GRID_SIZE as isize {
                        continue;
                    }
                    let nidx = (nz as usize) * GRID_SIZE + (nx as usize);
                    if nidx < mask.len() && mask[nidx] && !visited[nidx] {
                        visited[nidx] = true;
                        queue.push_back((nx as usize, nz as usize));
                    }
                }
            }
            components.push(comp);
        }
    }
    components
}

/// Computes landscape fragmentation (`m_eff`, LPI, interior core vs. edge), wildfire fuel-continuity
/// percolation (`-X` east-west span), and riparian thermal-refugia continuity across the `16 × 16` basin.
pub fn compute_watershed_connectivity_audit(tiles: &[TileState]) -> WatershedConnectivityAudit {
    let total_area_ha = tiles.len().max(1);
    let mut og_mask = vec![false; GRID_SIZE * GRID_SIZE];
    let mut fuel_mask = vec![false; GRID_SIZE * GRID_SIZE];
    let mut riparian_refugia_mask = vec![false; GRID_SIZE * GRID_SIZE];
    let mut riparian_corridor_ha = 0_usize;

    for t in tiles {
        let idx = t.z * GRID_SIZE + t.x;
        if idx >= og_mask.len() {
            continue;
        }
        // Mature / old-growth structural canopy threshold (old_growth_maturity >= 0.55 & canopy >= 0.60)
        if t.old_growth_maturity >= 0.55 && t.canopy_biomass >= 0.60 {
            og_mask[idx] = true;
        }
        // Contiguous elevated crown-fire fuel hazard (burn_risk >= 0.45 or ladder_fuels >= 0.55)
        if t.burn_risk >= 0.45 || t.ladder_fuels >= 0.55 {
            fuel_mask[idx] = true;
        }
        if t.ecotype == Ecotype::RiparianSalmonCreek {
            riparian_corridor_ha += 1;
            if t.soil_moisture >= 0.65 && t.bda_lwd_level >= 0.25 {
                riparian_refugia_mask[idx] = true;
            }
        }
    }

    let og_comps = connected_components_4(&og_mask);
    let old_growth_area_ha: usize = og_comps.iter().map(Vec::len).sum();
    let old_growth_patch_count = og_comps.len();
    let largest_old_growth_patch_ha = og_comps.iter().map(Vec::len).max().unwrap_or(0);
    let largest_patch_index_pct = (largest_old_growth_patch_ha as f32 / total_area_ha as f32) * 100.0;
    let sum_sq: f64 = og_comps
        .iter()
        .map(|c| {
            let a = c.len() as f64;
            a * a
        })
        .sum();
    // Jaeger (2000) Effective Mesh Size: m_eff = (1 / A_total) * sum(A_i^2)
    let effective_mesh_size_ha = (sum_sq / (total_area_ha as f64)) as f32;

    let mut interior_core_ha = 0_usize;
    let mut exposed_edge_ha = 0_usize;
    let mut perimeter_edges = 0_usize;
    for z in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let idx = z * GRID_SIZE + x;
            if !og_mask[idx] {
                continue;
            }
            let mut non_og_neighbors = 0_usize;
            for (dx, dz) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
                let nx = x as isize + dx;
                let nz = z as isize + dz;
                if nx < 0 || nz < 0 || nx >= GRID_SIZE as isize || nz >= GRID_SIZE as isize {
                    non_og_neighbors += 1;
                } else {
                    let nidx = (nz as usize) * GRID_SIZE + (nx as usize);
                    if !og_mask[nidx] {
                        non_og_neighbors += 1;
                    }
                }
            }
            perimeter_edges += non_og_neighbors;
            if non_og_neighbors == 0 {
                interior_core_ha += 1;
            } else {
                exposed_edge_ha += 1;
            }
        }
    }
    let edge_to_area_ratio = if old_growth_area_ha > 0 {
        perimeter_edges as f32 / old_growth_area_ha as f32
    } else {
        0.0
    };

    let fuel_comps = connected_components_4(&fuel_mask);
    let high_fuel_area_ha: usize = fuel_comps.iter().map(Vec::len).sum();
    let high_fuel_cluster_count = fuel_comps.len();
    let largest_fuel_cluster_ha = fuel_comps.iter().map(Vec::len).max().unwrap_or(0);
    let mut max_x_span = 0_usize;
    for comp in &fuel_comps {
        let mut min_x = GRID_SIZE;
        let mut max_x = 0_usize;
        for &(cx, _) in comp {
            min_x = min_x.min(cx);
            max_x = max_x.max(cx);
        }
        if !comp.is_empty() {
            max_x_span = max_x_span.max(max_x.saturating_sub(min_x) + 1);
        }
    }
    let east_west_fire_percolation_span_pct = (max_x_span as f32 / GRID_SIZE as f32) * 100.0;

    let rip_comps = connected_components_4(&riparian_refugia_mask);
    let largest_rip_refugia = rip_comps.iter().map(Vec::len).max().unwrap_or(0);
    let riparian_refugia_connected_pct = if riparian_corridor_ha > 0 {
        (largest_rip_refugia as f32 / riparian_corridor_ha as f32) * 100.0
    } else {
        0.0
    };

    WatershedConnectivityAudit {
        schema_version: "1.0".to_string(),
        total_area_ha: tiles.len(),
        old_growth_area_ha,
        old_growth_patch_count,
        largest_old_growth_patch_ha,
        largest_patch_index_pct,
        effective_mesh_size_ha,
        interior_core_ha,
        exposed_edge_ha,
        edge_to_area_ratio,
        high_fuel_area_ha,
        high_fuel_cluster_count,
        largest_fuel_cluster_ha,
        east_west_fire_percolation_span_pct,
        riparian_corridor_ha,
        riparian_refugia_connected_pct,
    }
}

/// Formats a [`WatershedConnectivityAudit`] as an RFC 4180 CSV single-row basin summary.
pub fn format_watershed_connectivity_csv(audit: &WatershedConnectivityAudit) -> String {
    format!(
        "total_area_ha,old_growth_area_ha,old_growth_patch_count,largest_old_growth_patch_ha,largest_patch_index_pct,effective_mesh_size_ha,interior_core_ha,exposed_edge_ha,edge_to_area_ratio,high_fuel_area_ha,high_fuel_cluster_count,largest_fuel_cluster_ha,east_west_fire_percolation_span_pct,riparian_corridor_ha,riparian_refugia_connected_pct\n{},{},{},{},{:.2},{:.3},{},{},{:.3},{},{},{},{:.2},{},{:.2}\n",
        audit.total_area_ha,
        audit.old_growth_area_ha,
        audit.old_growth_patch_count,
        audit.largest_old_growth_patch_ha,
        audit.largest_patch_index_pct,
        audit.effective_mesh_size_ha,
        audit.interior_core_ha,
        audit.exposed_edge_ha,
        audit.edge_to_area_ratio,
        audit.high_fuel_area_ha,
        audit.high_fuel_cluster_count,
        audit.largest_fuel_cluster_ha,
        audit.east_west_fire_percolation_span_pct,
        audit.riparian_corridor_ha,
        audit.riparian_refugia_connected_pct,
    )
}

/// Formats a [`WatershedConnectivityAudit`] as pretty-printed JSON.
pub fn format_watershed_connectivity_json(
    audit: &WatershedConnectivityAudit,
) -> Result<String, String> {
    serde_json::to_string_pretty(audit).map_err(|e| format!("Connectivity JSON error: {e}"))
}

/// PNW Coast Range hydrological water-balance, BDA hyporheic storage & stream thermal regime audit
/// (Oregon DEQ / EPA Coho Salmon thermal suitability thresholds: <= 16.0 C optimal, 16-18 C suboptimal, > 18 C stress).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatershedHydrologyAudit {
    pub schema_version: String,
    pub total_area_ha: usize,
    pub climate_regime: String,
    pub current_vpd_kpa: f32,
    pub mean_soil_moisture: f32,
    pub canopy_interception_pct: f32,
    pub baseflow_index: f32,
    pub peak_runoff_attenuation_pct: f32,
    pub bda_hyporheic_storage_m3: f32,
    pub mean_bda_lwd_level: f32,
    pub riparian_shade_pct: f32,
    pub summer_stream_temp_c: f32,
    pub bda_hyporheic_cooling_c: f32,
    pub coho_thermal_suitability: String,
    pub cold_water_refugia_reaches: usize,
    pub total_creek_reaches: usize,
    pub cold_water_refugia_pct: f32,
}

/// Computes PNW watershed hydrology, BDA hyporheic retention, Baseflow Index (BFI),
/// and summer Coho Salmon stream thermal regime across the 256 ha (`16 x 16`) grid.
pub fn compute_watershed_hydrology_audit(
    tiles: &[TileState],
    climate: ClimateRegime,
    day_of_year: f32,
) -> WatershedHydrologyAudit {
    let n = tiles.len().max(1) as f32;
    let current_vpd_kpa = compute_current_vpd_kpa(day_of_year, climate);
    let precip_factor = climate.precipitation_factor();

    let mut moisture_sum = 0.0_f32;
    let mut interception_sum = 0.0_f32;
    let mut infiltration_sum = 0.0_f32;
    let mut bda_storage_m3 = 0.0_f32;

    let mut creek_count = 0_usize;
    let mut creek_shade_sum = 0.0_f32;
    let mut creek_bda_sum = 0.0_f32;
    let mut creek_temp_sum = 0.0_f32;
    let mut creek_cooling_sum = 0.0_f32;
    let mut cold_refugia_reaches = 0_usize;

    // Regional ambient baseline summer stream temperature before shade & BDA hyporheic cooling
    let ambient_base_c = match climate {
        ClimateRegime::CoolWetLaNina => 19.2,
        ClimateRegime::NormalMaritime => 20.6,
        ClimateRegime::WarmDrySummer => 22.1,
        ClimateRegime::SevereVpdDrought => 23.6,
    };

    for t in tiles {
        moisture_sum += t.soil_moisture;
        // Multi-layered PNW conifer canopy intercepts ~12-34% of maritime rainfall
        let canopy_int = (0.08 + 0.18 * t.canopy_biomass + 0.08 * t.old_growth_maturity)
            .clamp(0.05, 0.36);
        interception_sum += canopy_int;

        // Organic forest floor, mycorrhizal soil, and BDA ponds drive subsurface infiltration vs flashy runoff
        let infil = (0.35
            + 0.30 * t.old_growth_maturity
            + 0.18 * t.native_understory
            + 0.14 * t.mycorrhizal_index
            + 0.12 * t.bda_lwd_level
            - 0.15 * t.invasive_cover)
            .clamp(0.18, 0.96);
        infiltration_sum += infil;

        if t.ecotype == Ecotype::RiparianSalmonCreek {
            creek_count += 1;
            // Each 1 ha creek reach with full BDA/LWD stores ~2,400 m^3 in beaver ponds & hyporheic gravel bars
            bda_storage_m3 += t.bda_lwd_level * 2400.0 * precip_factor;

            let shade = (0.25 * t.native_understory
                + 0.55 * t.canopy_biomass
                + 0.20 * t.old_growth_maturity)
                .clamp(0.08, 0.96);
            creek_shade_sum += shade;
            creek_bda_sum += t.bda_lwd_level;

            // Riparian shade reduces solar radiation heating up to 4.6 C; BDA hyporheic upwelling cools up to 2.8 C
            let shade_cooling_c = shade * 4.6;
            let bda_cooling_c = t.bda_lwd_level * 2.8 * (0.55 + 0.45 * t.soil_moisture);
            let reach_temp_c = (ambient_base_c - shade_cooling_c - bda_cooling_c).clamp(9.5, 25.0);

            creek_temp_sum += reach_temp_c;
            creek_cooling_sum += bda_cooling_c;
            if reach_temp_c <= 16.0 {
                cold_refugia_reaches += 1;
            }
        }
    }

    let mean_soil_moisture = moisture_sum / n;
    let canopy_interception_pct = (interception_sum / n) * 100.0;
    let mean_infiltration = infiltration_sum / n;
    let mean_bda_lwd_level = if creek_count > 0 {
        creek_bda_sum / (creek_count as f32)
    } else {
        0.0
    };
    let riparian_shade_pct = if creek_count > 0 {
        (creek_shade_sum / (creek_count as f32)) * 100.0
    } else {
        0.0
    };

    // Baseflow Index (BFI): proportion of annual stream discharge sustained by slow groundwater/hyporheic flow
    let baseflow_index = (mean_infiltration * 0.68
        + mean_soil_moisture * 0.22
        + mean_bda_lwd_level * 0.14)
        .clamp(0.20, 0.95);
    let peak_runoff_attenuation_pct = ((baseflow_index - 0.20) / 0.75 * 62.0
        + canopy_interception_pct * 0.55)
        .clamp(5.0, 82.0);

    let summer_stream_temp_c = if creek_count > 0 {
        creek_temp_sum / (creek_count as f32)
    } else {
        ambient_base_c
    };
    let bda_hyporheic_cooling_c = if creek_count > 0 {
        creek_cooling_sum / (creek_count as f32)
    } else {
        0.0
    };
    let cold_water_refugia_pct = if creek_count > 0 {
        (cold_refugia_reaches as f32 / creek_count as f32) * 100.0
    } else {
        0.0
    };
    let coho_thermal_suitability = if summer_stream_temp_c <= 16.0 {
        "Optimal (<=16.0 C Coho Core Refugia)".to_string()
    } else if summer_stream_temp_c <= 18.0 {
        "Suboptimal (16.0-18.0 C Marginal Rearing)".to_string()
    } else {
        "Thermal Stress (>18.0 C Impaired)".to_string()
    };

    WatershedHydrologyAudit {
        schema_version: "1.0".to_string(),
        total_area_ha: tiles.len(),
        climate_regime: climate.label().to_string(),
        current_vpd_kpa,
        mean_soil_moisture,
        canopy_interception_pct,
        baseflow_index,
        peak_runoff_attenuation_pct,
        bda_hyporheic_storage_m3: bda_storage_m3,
        mean_bda_lwd_level,
        riparian_shade_pct,
        summer_stream_temp_c,
        bda_hyporheic_cooling_c,
        coho_thermal_suitability,
        cold_water_refugia_reaches: cold_refugia_reaches,
        total_creek_reaches: creek_count,
        cold_water_refugia_pct,
    }
}

/// Formats a [`WatershedHydrologyAudit`] as an RFC 4180 CSV single-row summary.
pub fn format_watershed_hydrology_csv(audit: &WatershedHydrologyAudit) -> String {
    format!(
        "total_area_ha,climate_regime,current_vpd_kpa,mean_soil_moisture,canopy_interception_pct,baseflow_index,peak_runoff_attenuation_pct,bda_hyporheic_storage_m3,mean_bda_lwd_level,riparian_shade_pct,summer_stream_temp_c,bda_hyporheic_cooling_c,coho_thermal_suitability,cold_water_refugia_reaches,total_creek_reaches,cold_water_refugia_pct\n{},\"{}\",{:.3},{:.4},{:.2},{:.4},{:.2},{:.1},{:.4},{:.2},{:.2},{:.2},\"{}\",{},{},{:.2}\n",
        audit.total_area_ha,
        audit.climate_regime.replace('"', "\"\""),
        audit.current_vpd_kpa,
        audit.mean_soil_moisture,
        audit.canopy_interception_pct,
        audit.baseflow_index,
        audit.peak_runoff_attenuation_pct,
        audit.bda_hyporheic_storage_m3,
        audit.mean_bda_lwd_level,
        audit.riparian_shade_pct,
        audit.summer_stream_temp_c,
        audit.bda_hyporheic_cooling_c,
        audit.coho_thermal_suitability.replace('"', "\"\""),
        audit.cold_water_refugia_reaches,
        audit.total_creek_reaches,
        audit.cold_water_refugia_pct,
    )
}

/// Formats a [`WatershedHydrologyAudit`] as pretty-printed JSON.
pub fn format_watershed_hydrology_json(audit: &WatershedHydrologyAudit) -> Result<String, String> {
    serde_json::to_string_pretty(audit).map_err(|e| format!("Hydrology JSON error: {e}"))
}

pub fn build_initial_watershed(rng: &mut ChaCha8Rng) -> Vec<TileState> {
    let mut tiles = Vec::with_capacity(GRID_SIZE * GRID_SIZE);
    for z in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let xf = x as f32;
            let zf = z as f32;
            // Meandering Coast Range salmon creek running from NE ridge (15,2) toward SW valley (0,13)
            let creek_center_z = 13.2 - xf * 0.72 + (xf * 0.48).sin() * 1.35;
            let dist_to_creek = (zf - creek_center_z).abs();

            let ridge_dist = ((xf - 13.5).powi(2) + (zf - 13.0).powi(2)).sqrt();
            let og_core_dist = ((xf - 4.2).powi(2) + (zf - 4.5).powi(2)).sqrt();
            let clearcut_dist = ((xf - 11.8).powi(2) + (zf - 3.2).powi(2)).sqrt();

            let (ecotype, base_elev) = if dist_to_creek < 1.05 {
                (Ecotype::RiparianSalmonCreek, 0.25 + xf * 0.05)
            } else if og_core_dist < 4.3 {
                (
                    Ecotype::OldGrowthCore,
                    0.85 + (4.3 - og_core_dist) * 0.14 + rng.gen_range(-0.05..0.06),
                )
            } else if ridge_dist < 4.6 {
                (
                    Ecotype::UplandMeadowRidge,
                    1.65 + (4.6 - ridge_dist) * 0.28 + rng.gen_range(-0.04..0.08),
                )
            } else if clearcut_dist < 3.9 || x >= 13 && z <= 5 {
                (
                    Ecotype::DegradedClearcutEdge,
                    0.75 + xf * 0.04 + rng.gen_range(-0.04..0.05),
                )
            } else {
                (
                    Ecotype::DenseSecondGrowth,
                    0.90 + (xf * 0.05) + (zf * 0.04) + rng.gen_range(-0.06..0.06),
                )
            };

            let mut tile = match ecotype {
                Ecotype::OldGrowthCore => TileState {
                    x,
                    z,
                    elevation: base_elev,
                    ecotype,
                    old_growth_maturity: rng.gen_range(0.76..0.92),
                    canopy_biomass: rng.gen_range(0.82..0.95),
                    native_understory: rng.gen_range(0.68..0.85),
                    ladder_fuels: rng.gen_range(0.22..0.38),
                    soil_moisture: rng.gen_range(0.64..0.78),
                    invasive_cover: 0.0,
                    blackberry_cover: 0.01,
                    scotch_broom_cover: 0.0,
                    english_ivy_cover: if og_core_dist > 3.1 {
                        rng.gen_range(0.10..0.24)
                    } else {
                        rng.gen_range(0.0..0.04)
                    },
                    bda_lwd_level: 0.15,
                    snag_cavity_density: rng.gen_range(0.55..0.76),
                    mycorrhizal_index: rng.gen_range(0.74..0.90),
                    burn_risk: 0.18,
                    active_fire_intensity: 0.0,
                    recent_burn_scar: 0.0,
                    fire_retardant_wetness: 0.0,
                },
                Ecotype::DenseSecondGrowth => TileState {
                    x,
                    z,
                    elevation: base_elev,
                    ecotype,
                    old_growth_maturity: rng.gen_range(0.20..0.34),
                    canopy_biomass: rng.gen_range(0.64..0.78),
                    native_understory: rng.gen_range(0.20..0.34),
                    ladder_fuels: rng.gen_range(0.66..0.86),
                    soil_moisture: rng.gen_range(0.42..0.56),
                    invasive_cover: 0.0,
                    blackberry_cover: rng.gen_range(0.04..0.12),
                    scotch_broom_cover: rng.gen_range(0.0..0.05),
                    english_ivy_cover: rng.gen_range(0.06..0.18),
                    bda_lwd_level: 0.05,
                    snag_cavity_density: rng.gen_range(0.10..0.22),
                    mycorrhizal_index: rng.gen_range(0.28..0.42),
                    burn_risk: 0.55,
                    active_fire_intensity: 0.0,
                    recent_burn_scar: 0.0,
                    fire_retardant_wetness: 0.0,
                },
                Ecotype::RiparianSalmonCreek => TileState {
                    x,
                    z,
                    elevation: base_elev,
                    ecotype,
                    old_growth_maturity: rng.gen_range(0.28..0.45),
                    canopy_biomass: rng.gen_range(0.36..0.54),
                    native_understory: rng.gen_range(0.38..0.55),
                    ladder_fuels: rng.gen_range(0.12..0.24),
                    soil_moisture: rng.gen_range(0.62..0.76),
                    invasive_cover: 0.0,
                    blackberry_cover: rng.gen_range(0.22..0.44),
                    scotch_broom_cover: rng.gen_range(0.02..0.06),
                    english_ivy_cover: rng.gen_range(0.03..0.09),
                    bda_lwd_level: rng.gen_range(0.08..0.18),
                    snag_cavity_density: rng.gen_range(0.18..0.30),
                    mycorrhizal_index: rng.gen_range(0.40..0.56),
                    burn_risk: 0.14,
                    active_fire_intensity: 0.0,
                    recent_burn_scar: 0.0,
                    fire_retardant_wetness: 0.0,
                },
                Ecotype::DegradedClearcutEdge => TileState {
                    x,
                    z,
                    elevation: base_elev,
                    ecotype,
                    old_growth_maturity: rng.gen_range(0.04..0.12),
                    canopy_biomass: rng.gen_range(0.10..0.22),
                    native_understory: rng.gen_range(0.12..0.24),
                    ladder_fuels: rng.gen_range(0.32..0.48),
                    soil_moisture: rng.gen_range(0.26..0.38),
                    invasive_cover: 0.0,
                    blackberry_cover: rng.gen_range(0.30..0.48),
                    scotch_broom_cover: rng.gen_range(0.18..0.34),
                    english_ivy_cover: rng.gen_range(0.04..0.10),
                    bda_lwd_level: 0.0,
                    snag_cavity_density: rng.gen_range(0.04..0.12),
                    mycorrhizal_index: rng.gen_range(0.10..0.20),
                    burn_risk: 0.62,
                    active_fire_intensity: 0.0,
                    recent_burn_scar: 0.0,
                    fire_retardant_wetness: 0.0,
                },
                Ecotype::UplandMeadowRidge => TileState {
                    x,
                    z,
                    elevation: base_elev,
                    ecotype,
                    old_growth_maturity: rng.gen_range(0.32..0.48),
                    canopy_biomass: rng.gen_range(0.34..0.50),
                    native_understory: rng.gen_range(0.42..0.58),
                    ladder_fuels: rng.gen_range(0.44..0.64),
                    soil_moisture: rng.gen_range(0.28..0.42),
                    invasive_cover: 0.0,
                    blackberry_cover: rng.gen_range(0.05..0.14),
                    scotch_broom_cover: rng.gen_range(0.22..0.42),
                    english_ivy_cover: 0.01,
                    bda_lwd_level: 0.0,
                    snag_cavity_density: rng.gen_range(0.22..0.36),
                    mycorrhizal_index: rng.gen_range(0.34..0.48),
                    burn_risk: 0.66,
                    active_fire_intensity: 0.0,
                    recent_burn_scar: 0.0,
                    fire_retardant_wetness: 0.0,
                },
            };
            tile.sync_invasive_total();
            tile.recompute_burn_risk(1.3);
            tiles.push(tile);
        }
    }
    tiles
}

pub fn compute_current_vpd_kpa(day_of_year: f32, regime: ClimateRegime) -> f32 {
    // Peak drying occurs around day 145 (mid-late Season::Summer in western Oregon: days 91.25..182.5)
    let phase = ((day_of_year - 145.0) / DAYS_PER_YEAR) * std::f32::consts::TAU;
    let summer_bell = ((phase.cos() + 1.0) * 0.5).powf(1.7);
    let winter_floor = 0.52;
    winter_floor + (regime.peak_summer_vpd_kpa() - winter_floor) * summer_bell
}

pub fn step_watershed_ecology(
    tiles: &mut [TileState],
    dt_days: f32,
    day_of_year: f32,
    regime: ClimateRegime,
    flying_squirrel_mycophagy_bonus: f32,
    beaver_dam_maintenance_bonus: f32,
    rng: &mut ChaCha8Rng,
) -> (usize, usize) {
    let dt_yr = (dt_days / DAYS_PER_YEAR).clamp(0.0, 0.25);
    let current_vpd = compute_current_vpd_kpa(day_of_year, regime);
    let season = Season::from_day_of_year(day_of_year);
    let precip = regime.precipitation_factor()
        * match season {
            Season::Winter => 1.35,
            Season::Spring => 1.15,
            Season::Autumn => 1.05,
            Season::Summer => 0.28,
        };

    // Snapshot BDA pond water-table support and fire neighbor intensities
    let mut bda_support = vec![0.0_f32; tiles.len()];
    let mut fire_neighbor_pressure = vec![0.0_f32; tiles.len()];
    let mut invasive_seed_pressure = vec![0.0_f32; tiles.len()];

    for z in 0..GRID_SIZE {
        for x in 0..GRID_SIZE {
            let idx = z * GRID_SIZE + x;
            let mut hydro = 0.0_f32;
            let mut fire_in = 0.0_f32;
            let mut inv_in = 0.0_f32;

            for dz in -2_isize..=2 {
                for dx in -2_isize..=2 {
                    let nx = x as isize + dx;
                    let nz = z as isize + dz;
                    if nx < 0
                        || nz < 0
                        || nx >= GRID_SIZE as isize
                        || nz >= GRID_SIZE as isize
                    {
                        continue;
                    }
                    let nidx = (nz as usize) * GRID_SIZE + (nx as usize);
                    let dist = ((dx * dx + dz * dz) as f32).sqrt().max(0.5);
                    let ntile = &tiles[nidx];
                    if ntile.ecotype == Ecotype::RiparianSalmonCreek {
                        let pool_strength = 0.25 + ntile.bda_lwd_level * 0.85;
                        hydro += (pool_strength / (dist * 1.15)).min(0.45);
                    }
                    if dist <= 1.5 && (dx != 0 || dz != 0) {
                        if ntile.active_fire_intensity > 0.15 {
                            // Upslope + explicit PNW offshore east-wind (-X) advection vector
                            let slope_boost =
                                (tiles[idx].elevation - ntile.elevation).clamp(-0.2, 0.5) * 0.45;
                            let wind_align = (dx as f32) / dist;
                            let east_wind_factor = (1.0 + wind_align * 0.48).max(0.45);
                            fire_in += (ntile.active_fire_intensity / dist)
                                * (1.0 + slope_boost)
                                * east_wind_factor;
                        }
                        if ntile.invasive_cover > 0.28 {
                            inv_in += (ntile.invasive_cover - 0.22) * 0.12 / dist;
                        }
                    }
                }
            }
            bda_support[idx] = hydro.clamp(0.0, 0.55);
            fire_neighbor_pressure[idx] = fire_in;
            invasive_seed_pressure[idx] = inv_in;
        }
    }

    let mut active_fires = 0_usize;
    let mut new_ignitions = 0_usize;

    for (idx, tile) in tiles.iter_mut().enumerate() {
        // Beavers naturally reinforce existing BDAs along riparian creek reaches
        if tile.ecotype == Ecotype::RiparianSalmonCreek && tile.bda_lwd_level > 0.12 {
            tile.bda_lwd_level =
                (tile.bda_lwd_level + beaver_dam_maintenance_bonus * 0.09 * dt_yr).clamp(0.0, 1.0);
        }

        // Soil moisture balance: winter recharge + BDA hyporheic water table - VPD drying
        let canopy_shade = tile.canopy_biomass * 0.24 + tile.old_growth_maturity * 0.18;
        let target_moisture = (0.30 * precip + bda_support[idx] + canopy_shade
            - (current_vpd - 0.8).max(0.0) * 0.14)
            .clamp(0.10, 0.96);
        tile.soil_moisture += (target_moisture - tile.soil_moisture) * (dt_days * 0.08).min(1.0);

        // Retardant / manual wetting decays gently over ~45 days
        tile.fire_retardant_wetness =
            (tile.fire_retardant_wetness - dt_days * 0.022).max(0.0);
        tile.recent_burn_scar = (tile.recent_burn_scar - dt_yr * 0.38).max(0.0);

        // Invasive species spread if native canopy/understory leaves open niches
        let shade_suppression = (tile.canopy_biomass * 0.65 + tile.native_understory * 0.35)
            .clamp(0.0, 0.95);
        let open_niche = (1.0 - shade_suppression).max(0.06);
        match tile.ecotype {
            Ecotype::DegradedClearcutEdge => {
                if tile.blackberry_cover > 0.02 || invasive_seed_pressure[idx] > 0.05 {
                    tile.blackberry_cover +=
                        (0.11 * open_niche + invasive_seed_pressure[idx] * 0.08) * dt_yr;
                }
                if tile.scotch_broom_cover > 0.02 {
                    tile.scotch_broom_cover += 0.09 * open_niche * dt_yr;
                }
            }
            Ecotype::RiparianSalmonCreek => {
                if tile.blackberry_cover > 0.03 {
                    tile.blackberry_cover += 0.08 * open_niche * dt_yr;
                }
            }
            Ecotype::UplandMeadowRidge => {
                if tile.scotch_broom_cover > 0.02 || invasive_seed_pressure[idx] > 0.05 {
                    tile.scotch_broom_cover +=
                        (0.10 * open_niche + invasive_seed_pressure[idx] * 0.07) * dt_yr;
                }
            }
            Ecotype::OldGrowthCore | Ecotype::DenseSecondGrowth => {
                if tile.english_ivy_cover > 0.02 || invasive_seed_pressure[idx] > 0.06 {
                    tile.english_ivy_cover +=
                        (0.055 * (1.0 - tile.native_understory * 0.5)
                            + invasive_seed_pressure[idx] * 0.04)
                            * dt_yr;
                }
            }
        }
        tile.sync_invasive_total();

        // Natural forest succession, mycorrhizal symbiosis & old-growth recruitment
        let inv_drag = (1.0 - tile.invasive_cover * 0.82).max(0.10);
        let moisture_growth = (tile.soil_moisture * 1.35).clamp(0.25, 1.15);
        let myco_boost = 1.0 + tile.mycorrhizal_index * 0.55 + flying_squirrel_mycophagy_bonus * 0.25;

        tile.mycorrhizal_index = (tile.mycorrhizal_index
            + (0.045 * tile.canopy_biomass + flying_squirrel_mycophagy_bonus * 0.05)
                * inv_drag
                * dt_yr)
            .clamp(0.05, 1.0);

        tile.native_understory = (tile.native_understory
            + 0.065 * moisture_growth * inv_drag * myco_boost * (1.0 - tile.ladder_fuels * 0.45)
                * dt_yr
            - tile.invasive_cover * 0.035 * dt_yr)
            .clamp(0.05, 1.0);

        if tile.ecotype != Ecotype::RiparianSalmonCreek {
            tile.canopy_biomass = (tile.canopy_biomass
                + 0.048 * moisture_growth * inv_drag * myco_boost * dt_yr)
                .clamp(0.08, 1.0);
        } else {
            tile.canopy_biomass = (tile.canopy_biomass
                + 0.042 * (0.6 + tile.bda_lwd_level * 0.6) * inv_drag * dt_yr)
                .clamp(0.20, 0.88);
        }

        // Old-growth structural recruitment accelerates when dense second-growth is thinned & free of ivy
        let spacing_bonus = if tile.ladder_fuels < 0.42 { 1.45 } else { 0.65 };
        tile.old_growth_maturity = (tile.old_growth_maturity
            + 0.036 * tile.canopy_biomass * spacing_bonus * myco_boost * inv_drag * dt_yr)
            .clamp(0.04, 1.0);

        // Fine surface fuels slowly accumulate in dense un-thinned stands
        if tile.ecotype == Ecotype::DenseSecondGrowth || tile.ecotype == Ecotype::UplandMeadowRidge {
            tile.ladder_fuels = (tile.ladder_fuels + 0.038 * dt_yr).clamp(0.06, 0.95);
        } else if tile.ecotype == Ecotype::OldGrowthCore {
            tile.ladder_fuels = (tile.ladder_fuels + 0.018 * dt_yr).clamp(0.06, 0.75);
        }

        tile.snag_cavity_density = (tile.snag_cavity_density
            + 0.025 * tile.old_growth_maturity * dt_yr)
            .clamp(0.04, 1.0);

        tile.recompute_burn_risk(current_vpd);

        // Simulated summer dry-lightning ignitions & percolation spread
        if tile.active_fire_intensity > 0.0 {
            active_fires += 1;
            // Rain, wet riparian refugia, or low burn risk naturally quench fire
            let quench = (1.0 - tile.burn_risk) * 0.09
                + tile.soil_moisture * 0.06
                + tile.fire_retardant_wetness * 0.35
                + if season == Season::Winter || season == Season::Spring {
                    0.14
                } else {
                    0.02
                };
            tile.active_fire_intensity -= quench * dt_days;

            // Moderate/high fire consumes ladder fuels & invasives; crown damage occurs ONLY if ladder_fuels > 0.55
            let burn_step = (tile.active_fire_intensity * 0.035 * dt_days).min(0.25);
            tile.ladder_fuels = (tile.ladder_fuels - burn_step * 1.4).max(0.05);
            tile.scotch_broom_cover = (tile.scotch_broom_cover - burn_step * 1.1).max(0.0);
            tile.blackberry_cover = (tile.blackberry_cover - burn_step * 0.8).max(0.0);
            tile.sync_invasive_total();

            if tile.ladder_fuels > 0.52 && tile.burn_risk > 0.58 {
                // High-severity torching in un-thinned ladder-fuel stands
                tile.canopy_biomass = (tile.canopy_biomass - burn_step * 0.45).max(0.12);
                tile.old_growth_maturity = (tile.old_growth_maturity - burn_step * 0.25).max(0.08);
                tile.snag_cavity_density = (tile.snag_cavity_density + burn_step * 0.18).min(0.95);
            } else {
                // Beneficial low-severity surface underburn in restored fire-resilient stands!
                tile.native_understory = (tile.native_understory + burn_step * 0.12).min(1.0);
            }

            if tile.active_fire_intensity <= 0.02 {
                tile.active_fire_intensity = 0.0;
                tile.recent_burn_scar = 0.55;
            }
        } else if tile.recent_burn_scar < 0.25 && tile.fire_retardant_wetness < 0.20 {
            // Neighbor percolation spread
            if fire_neighbor_pressure[idx] > 0.32 && tile.burn_risk > 0.36 {
                let spread_prob =
                    ((fire_neighbor_pressure[idx] * tile.burn_risk) * 0.22 * dt_days).min(0.65);
                if rng.gen::<f32>() < spread_prob {
                    tile.active_fire_intensity = (0.45 + tile.burn_risk * 0.45).min(0.95);
                    active_fires += 1;
                    new_ignitions += 1;
                }
            } else if season == Season::Summer
                && current_vpd > 2.25
                && tile.burn_risk > 0.58
            {
                // Natural summer dry-lightning strike on exposed high-burn-risk stands
                let lightning_prob = (tile.burn_risk - 0.52) * 0.0022 * dt_days;
                if rng.gen::<f32>() < lightning_prob {
                    tile.active_fire_intensity = 0.68;
                    active_fires += 1;
                    new_ignitions += 1;
                }
            }
        }
    }

    (active_fires, new_ignitions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn vpd_peaks_inside_summer_season() {
        let mut best_day = 0.0_f32;
        let mut best_vpd = f32::NEG_INFINITY;
        for d in 0..365 {
            let day = d as f32;
            let vpd = compute_current_vpd_kpa(day, ClimateRegime::SevereVpdDrought);
            if vpd > best_vpd {
                best_vpd = vpd;
                best_day = day;
            }
        }
        assert_eq!(
            Season::from_day_of_year(best_day),
            Season::Summer,
            "Peak VPD occurred on day {best_day}, expected Season::Summer"
        );
        assert!((best_vpd - ClimateRegime::SevereVpdDrought.peak_summer_vpd_kpa()).abs() < 0.01);
        assert!(best_vpd > compute_current_vpd_kpa(225.0, ClimateRegime::SevereVpdDrought) + 0.5);
    }

    #[test]
    fn offshore_east_wind_advects_wildfire_westward() {
        let mut rng = ChaCha8Rng::seed_from_u64(77);
        let mut tiles = build_initial_watershed(&mut rng);
        for t in &mut tiles {
            t.elevation = 1.0;
            t.active_fire_intensity = 0.0;
            t.recent_burn_scar = 0.0;
            t.fire_retardant_wetness = 0.0;
            t.burn_risk = 0.90;
            t.ladder_fuels = 0.85;
            t.soil_moisture = 0.15;
        }
        // Ignite center tile (8, 8) and run repeated trials to check directional spread (-X vs +X)
        let mut west_ignitions = 0_usize;
        let mut east_ignitions = 0_usize;
        for trial in 0..40_u64 {
            let mut trial_tiles = tiles.clone();
            trial_tiles[8 * GRID_SIZE + 8].active_fire_intensity = 0.90;
            let mut trial_rng = ChaCha8Rng::seed_from_u64(100 + trial);
            step_watershed_ecology(
                &mut trial_tiles,
                1.0,
                145.0,
                ClimateRegime::SevereVpdDrought,
                0.0,
                0.0,
                &mut trial_rng,
            );
            if trial_tiles[8 * GRID_SIZE + 7].active_fire_intensity > 0.0 {
                west_ignitions += 1;
            }
            if trial_tiles[8 * GRID_SIZE + 9].active_fire_intensity > 0.0 {
                east_ignitions += 1;
            }
        }
        assert!(
            west_ignitions > east_ignitions,
            "Offshore east wind (-X) must drive higher westward spread ({west_ignitions}) than eastward ({east_ignitions})"
        );
    }

    #[test]
    fn hydrology_audit_shows_bda_and_shade_cool_summer_creek_and_boost_bfi() {
        let mut rng = ChaCha8Rng::seed_from_u64(2026);
        let degraded = build_initial_watershed(&mut rng);
        let mut restored = degraded.clone();
        for t in &mut restored {
            t.old_growth_maturity = 0.88;
            t.canopy_biomass = 0.90;
            t.native_understory = 0.85;
            t.mycorrhizal_index = 0.85;
            t.invasive_cover = 0.02;
            t.soil_moisture = 0.82;
            if t.ecotype == Ecotype::RiparianSalmonCreek {
                t.bda_lwd_level = 0.92;
            }
        }
        let deg_audit =
            compute_watershed_hydrology_audit(&degraded, ClimateRegime::WarmDrySummer, 145.0);
        let res_audit =
            compute_watershed_hydrology_audit(&restored, ClimateRegime::WarmDrySummer, 145.0);

        assert!(res_audit.baseflow_index > deg_audit.baseflow_index + 0.10);
        assert!(res_audit.peak_runoff_attenuation_pct > deg_audit.peak_runoff_attenuation_pct);
        assert!(res_audit.bda_hyporheic_storage_m3 > deg_audit.bda_hyporheic_storage_m3);
        assert!(res_audit.summer_stream_temp_c < deg_audit.summer_stream_temp_c - 1.5);
        assert!(res_audit.summer_stream_temp_c <= 16.0);
        assert!(res_audit.coho_thermal_suitability.starts_with("Optimal"));
        assert!(res_audit.cold_water_refugia_pct >= 99.0);

        let csv = format_watershed_hydrology_csv(&res_audit);
        assert_eq!(csv.lines().count(), 2);
        assert!(csv.starts_with("total_area_ha,climate_regime,current_vpd_kpa"));

        let json = format_watershed_hydrology_json(&res_audit).expect("hydrology json");
        let parsed: WatershedHydrologyAudit =
            serde_json::from_str(&json).expect("parse hydrology json");
        assert_eq!(parsed.total_area_ha, 256);
        assert_eq!(parsed.total_creek_reaches, res_audit.total_creek_reaches);
    }
}

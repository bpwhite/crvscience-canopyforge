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

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(unsafe_code)]

use canopyforge::app::{render_headless_screenshot, CanopyForgeApp};
use canopyforge::{
    compute_watershed_allometry_audit, compute_watershed_biodiversity_audit,
    compute_watershed_carbon_audit, compute_watershed_connectivity_audit,
    compute_watershed_fire_roi_audit, compute_watershed_hydrology_audit,
    export_century_scorecard_files, format_watershed_allometry_csv,
    format_watershed_allometry_json, format_watershed_biodiversity_csv,
    format_watershed_biodiversity_json, format_watershed_carbon_csv,
    format_watershed_connectivity_csv, format_watershed_connectivity_json,
    format_watershed_fire_roi_csv, format_watershed_fire_roi_json,
    format_watershed_hydrology_csv, format_watershed_hydrology_json,
};
use canopyforge::icon::app_egui_icon;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_parent_console_if_cli_args() {
    if std::env::args_os().len() > 1 {
        unsafe {
            let _ = windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "canopyforge",
    version = "1.0.0",
    about = "Native safe-Rust 3D isometric PNW old-growth ecosystem recovery idle & stewardship game"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Deterministic RNG watershed generation seed
    #[arg(long, global = true, default_value_t = 2026)]
    seed: u64,

    /// Render an offscreen 1600x1000 RGBA PNG screenshot without opening a GUI window
    #[arg(long)]
    headless_screenshot: Option<PathBuf>,

    /// Select camera preset view (1=Full Watershed Iso, 2=Mid-Canopy Stand, 3=Creek & BDA Pool)
    #[arg(long, default_value_t = 1)]
    screenshot_view: u8,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Launch the hardware-accelerated WGPU 3D desktop game (default)
    Gui,
    /// Run headless multi-year stewardship audit simulation for testing/benchmarking
    Simulate {
        #[arg(long, default_value_t = 8)]
        years: u32,
        #[arg(long)]
        export_json: Option<String>,
        #[arg(long)]
        export_carbon_csv: Option<PathBuf>,
        #[arg(long)]
        export_connectivity_csv: Option<PathBuf>,
        #[arg(long)]
        export_connectivity_json: Option<PathBuf>,
        #[arg(long)]
        export_hydrology_csv: Option<PathBuf>,
        #[arg(long)]
        export_hydrology_json: Option<PathBuf>,
        #[arg(long)]
        export_biodiversity_csv: Option<PathBuf>,
        #[arg(long)]
        export_biodiversity_json: Option<PathBuf>,
        #[arg(long)]
        export_fire_roi_csv: Option<PathBuf>,
        #[arg(long)]
        export_fire_roi_json: Option<PathBuf>,
        #[arg(long)]
        export_allometry_csv: Option<PathBuf>,
        #[arg(long)]
        export_allometry_json: Option<PathBuf>,
    },
    /// Run 100-year watershed scenario comparison (Passive vs Balanced vs Severe Drought) and export JSON/CSV scorecard
    Scorecard {
        #[arg(long, default_value_t = 100)]
        years: u32,
        #[arg(long, default_value = "exports")]
        out_dir: PathBuf,
    },
}

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    attach_parent_console_if_cli_args();

    let cli = Cli::parse();

    if let Some(out_path) = &cli.headless_screenshot {
        if let Err(err) = render_headless_screenshot(out_path, cli.screenshot_view) {
            eprintln!("Headless screenshot error: {err}");
            std::process::exit(1);
        }
        println!(
            "Rendered offscreen 1600x1000 screenshot (view {}) -> {}",
            cli.screenshot_view,
            out_path.display()
        );
        return Ok(());
    }

    match cli.command.unwrap_or(Commands::Gui) {
        Commands::Gui => {
            let native_options = eframe::NativeOptions {
                viewport: eframe::egui::ViewportBuilder::default()
                    .with_title("CanopyForge v1.0.0 — PNW Old-Growth Ecosystem Recovery")
                    .with_icon(app_egui_icon())
                    .with_inner_size([1440.0, 900.0])
                    .with_min_inner_size([1024.0, 680.0]),
                renderer: eframe::Renderer::Wgpu,
                ..Default::default()
            };
            let seed = cli.seed;
            eframe::run_native(
                "canopyforge",
                native_options,
                Box::new(move |cc| Ok(Box::new(CanopyForgeApp::init_with_eframe(cc, seed)))),
            )
        }
        Commands::Simulate {
            years,
            export_json,
            export_carbon_csv,
            export_connectivity_csv,
            export_connectivity_json,
            export_hydrology_csv,
            export_hydrology_json,
            export_biodiversity_csv,
            export_biodiversity_json,
            export_fire_roi_csv,
            export_fire_roi_json,
            export_allometry_csv,
            export_allometry_json,
        } => {
            let mut app = CanopyForgeApp::new_simulation(cli.seed, None);
            app.sim_speed_mult = 10.0;
            let target_year = 1 + years;
            while app.ledger.current_year < target_year {
                app.step_simulation(0.1);
            }
            let carbon_audit = compute_watershed_carbon_audit(&app.tiles);
            let conn_audit = compute_watershed_connectivity_audit(&app.tiles);
            let hydro_audit = compute_watershed_hydrology_audit(
                &app.tiles,
                app.climate_regime,
                app.day_of_year,
            );
            let bio_audit =
                compute_watershed_biodiversity_audit(&app.tiles, &app.populations);
            let fire_roi_audit = compute_watershed_fire_roi_audit(
                &app.tiles,
                app.climate_regime,
                app.day_of_year,
            );
            let allom_audit = compute_watershed_allometry_audit(
                &app.tiles,
                app.climate_regime,
                app.day_of_year,
            );
            println!(
                "Completed {} simulated PNW watershed years | ERI: {:.2}/100 | Carbon: {:.0} tCO2e ({:.1}% fire-resilient, {:.1}% riparian refugia) | Next Grant: ${:.0}",
                years,
                app.ecological_recovery_index(),
                carbon_audit.total_co2e_tonnes,
                carbon_audit.fire_resilient_carbon_pct,
                carbon_audit.riparian_refugia_pct,
                app.ledger.annual_grant
            );
            println!(
                "Landscape Connectivity: Old-Growth {} ha ({} patches, m_eff={:.2} ha, LPI={:.1}%, Core={} ha) | Fuel Percolation: {} clusters, E-W span {:.1}%",
                conn_audit.old_growth_area_ha,
                conn_audit.old_growth_patch_count,
                conn_audit.effective_mesh_size_ha,
                conn_audit.largest_patch_index_pct,
                conn_audit.interior_core_ha,
                conn_audit.high_fuel_cluster_count,
                conn_audit.east_west_fire_percolation_span_pct
            );
            println!(
                "Watershed Hydrology & Thermal Regime: BFI={:.3} | Runoff Attenuation {:.1}% | BDA Hyporheic Storage {:.0} m^3 | Summer Stream {:.2} C (-{:.2} C BDA cooling, {:.1}% cold refugia: {})",
                hydro_audit.baseflow_index,
                hydro_audit.peak_runoff_attenuation_pct,
                hydro_audit.bda_hyporheic_storage_m3,
                hydro_audit.summer_stream_temp_c,
                hydro_audit.bda_hyporheic_cooling_c,
                hydro_audit.cold_water_refugia_pct,
                hydro_audit.coho_thermal_suitability
            );
            println!(
                "Wildlife Viability & Trophic Synergy: H'={:.3} | J'={:.3} | 1-D={:.3} | Secure={}/{} | Owl-Squirrel={:.1}:1 | Beaver-Coho={:.1}/100 ({})",
                bio_audit.shannon_diversity_h,
                bio_audit.pielou_evenness_j,
                bio_audit.simpson_diversity_1_minus_d,
                bio_audit.secure_species_count,
                bio_audit.species_count,
                bio_audit.owl_squirrel_prey_ratio,
                bio_audit.beaver_coho_synergy_score,
                bio_audit.trophic_integrity_label
            );
            println!(
                "Wildfire Byram/Van Wagner & Stewardship ROI: Mean IB={:.1} kW/m (Max {:.1}) | Flame={:.2} m | Crown Hazard={:.1}% (Active={}, Passive={}) | Top ROI={} ({:.4}/$10k)",
                fire_roi_audit.mean_byram_intensity_kw_m,
                fire_roi_audit.max_byram_intensity_kw_m,
                fire_roi_audit.mean_flame_length_m,
                fire_roi_audit.crown_hazard_pct,
                fire_roi_audit.active_crown_sectors,
                fire_roi_audit.passive_torching_sectors,
                fire_roi_audit.top_priority_action,
                fire_roi_audit.top_priority_burn_reduction_per_10k
            );
            println!(
                "Stand Allometry, NWFP OGSI & Ecosystem Valuation: QMD={:.1} cm | BA={:.1} m^2/ha | Reineke RD={:.1}% (Overstocked={}) | OGSI={:.1}/100 (OG={} ha) | EcoServices=${:.0}/yr (BCR={:.2}x, 50yr NPV=${:.2}M)",
                allom_audit.mean_qmd_cm,
                allom_audit.mean_basal_area_m2_ha,
                allom_audit.mean_relative_density * 100.0,
                allom_audit.overstocked_sectors,
                allom_audit.mean_ogsi_score,
                allom_audit.ogsi_old_growth_sectors,
                allom_audit.annual_ecosystem_services_total_usd,
                allom_audit.annual_stewardship_bcr,
                allom_audit.ecosystem_services_npv_50yr_usd / 1_000_000.0
            );
            for pop in &app.populations {
                println!(
                    "  - {:<26} ({:<30}): {:>6.1} / K {:>6.1} {} ({:+.1}%/yr)",
                    pop.species.common_name(),
                    pop.species.scientific_name(),
                    pop.count,
                    pop.carrying_capacity,
                    pop.species.unit_label(),
                    pop.annual_recovery_rate_pct
                );
            }
            if let Some(out_path) = export_json {
                if let Ok(json) = app.export_save_state("cli_benchmark").to_json_pretty() {
                    let _ = fs::write(&out_path, json);
                    println!("Exported JSON save snapshot to {}", out_path);
                }
            }
            if let Some(csv_path) = export_carbon_csv {
                let csv = format_watershed_carbon_csv(&carbon_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Carbon CSV export error: {err}");
                    std::process::exit(1);
                }
                println!("Exported Carbon & Refugia CSV to {}", csv_path.display());
            }
            if let Some(csv_path) = export_connectivity_csv {
                let csv = format_watershed_connectivity_csv(&conn_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Connectivity CSV export error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "Exported Connectivity & Percolation CSV to {}",
                    csv_path.display()
                );
            }
            if let Some(json_path) = export_connectivity_json {
                match format_watershed_connectivity_json(&conn_audit) {
                    Ok(json) => {
                        if let Err(err) = fs::write(&json_path, json) {
                            eprintln!("Connectivity JSON export error: {err}");
                            std::process::exit(1);
                        }
                        println!(
                            "Exported Connectivity & Percolation JSON to {}",
                            json_path.display()
                        );
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        std::process::exit(1);
                    }
                }
            }
            if let Some(csv_path) = export_hydrology_csv {
                let csv = format_watershed_hydrology_csv(&hydro_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Hydrology CSV export error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "Exported Hydrology & Stream Thermal CSV to {}",
                    csv_path.display()
                );
            }
            if let Some(json_path) = export_hydrology_json {
                match format_watershed_hydrology_json(&hydro_audit) {
                    Ok(json) => {
                        if let Err(err) = fs::write(&json_path, json) {
                            eprintln!("Hydrology JSON export error: {err}");
                            std::process::exit(1);
                        }
                        println!(
                            "Exported Hydrology & Stream Thermal JSON to {}",
                            json_path.display()
                        );
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        std::process::exit(1);
                    }
                }
            }
            if let Some(csv_path) = export_biodiversity_csv {
                let csv = format_watershed_biodiversity_csv(&bio_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Biodiversity CSV export error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "Exported Wildlife Viability & Biodiversity CSV to {}",
                    csv_path.display()
                );
            }
            if let Some(json_path) = export_biodiversity_json {
                match format_watershed_biodiversity_json(&bio_audit) {
                    Ok(json) => {
                        if let Err(err) = fs::write(&json_path, json) {
                            eprintln!("Biodiversity JSON export error: {err}");
                            std::process::exit(1);
                        }
                        println!(
                            "Exported Wildlife Viability & Biodiversity JSON to {}",
                            json_path.display()
                        );
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        std::process::exit(1);
                    }
                }
            }
            if let Some(csv_path) = export_fire_roi_csv {
                let csv = format_watershed_fire_roi_csv(&fire_roi_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Fire ROI CSV export error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "Exported Wildfire Behavior & Stewardship ROI CSV to {}",
                    csv_path.display()
                );
            }
            if let Some(json_path) = export_fire_roi_json {
                match format_watershed_fire_roi_json(&fire_roi_audit) {
                    Ok(json) => {
                        if let Err(err) = fs::write(&json_path, json) {
                            eprintln!("Fire ROI JSON export error: {err}");
                            std::process::exit(1);
                        }
                        println!(
                            "Exported Wildfire Behavior & Stewardship ROI JSON to {}",
                            json_path.display()
                        );
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        std::process::exit(1);
                    }
                }
            }
            if let Some(csv_path) = export_allometry_csv {
                let csv = format_watershed_allometry_csv(&allom_audit);
                if let Err(err) = fs::write(&csv_path, csv) {
                    eprintln!("Allometry CSV export error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "Exported Stand Allometry, OGSI & Valuation CSV to {}",
                    csv_path.display()
                );
            }
            if let Some(json_path) = export_allometry_json {
                match format_watershed_allometry_json(&allom_audit) {
                    Ok(json) => {
                        if let Err(err) = fs::write(&json_path, json) {
                            eprintln!("Allometry JSON export error: {err}");
                            std::process::exit(1);
                        }
                        println!(
                            "Exported Stand Allometry, OGSI & Valuation JSON to {}",
                            json_path.display()
                        );
                    }
                    Err(err) => {
                        eprintln!("{err}");
                        std::process::exit(1);
                    }
                }
            }
            Ok(())
        }
        Commands::Scorecard { years, out_dir } => {
            match export_century_scorecard_files(&out_dir, cli.seed, years) {
                Ok((jp, cp, sc)) => {
                    println!(
                        "Completed {}-year watershed scorecard (seed {}): Active vs Passive ERI delta {:+.2}, Burn Risk delta {:+.4}, Carbon {:+.0} tCO2e",
                        sc.horizon_years,
                        sc.seed,
                        sc.eri_advantage_active_vs_passive,
                        sc.burn_risk_reduction_active_vs_passive,
                        sc.carbon_gain_active_vs_passive_tco2e
                    );
                    for row in &sc.scenarios {
                        println!(
                            "  - {:<38} | ERI {:.2} -> {:.2} ({:+.2}) | Burn {:.1}% | Owl {:.1} | {:.0} tCO2e ({:.1}% res.)",
                            row.scenario_label,
                            row.initial_eri,
                            row.final_eri,
                            row.eri_delta,
                            row.final_burn_risk * 100.0,
                            row.owl_habitat_index,
                            row.final_co2e_tonnes,
                            row.fire_resilient_carbon_pct
                        );
                    }
                    println!("Wrote JSON -> {} and CSV -> {}", jp.display(), cp.display());
                }
                Err(err) => {
                    eprintln!("Scorecard export error: {err}");
                    std::process::exit(1);
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_headless_screenshot_and_view() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "--headless-screenshot",
            "validation/headless_screenshot_2.png",
            "--screenshot-view",
            "2",
        ])
        .expect("clap parses headless screenshot arguments");
        assert_eq!(
            parsed.headless_screenshot,
            Some(PathBuf::from("validation/headless_screenshot_2.png"))
        );
        assert_eq!(parsed.screenshot_view, 2);
    }

    #[test]
    fn cli_parses_simulate_subcommand_with_trailing_global_seed() {
        let parsed = Cli::try_parse_from(["canopyforge", "simulate", "--years", "4", "--seed", "42"])
            .expect("clap parses simulate with trailing --seed");
        assert_eq!(parsed.seed, 42);
        match parsed.command {
            Some(Commands::Simulate { years, .. }) => assert_eq!(years, 4),
            other => panic!("Expected Simulate command, got {:?}", other),
        }
    }

    #[test]
    fn cli_parses_scorecard_subcommand_with_years_and_out_dir() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "scorecard",
            "--years",
            "100",
            "--out-dir",
            "custom_exports",
            "--seed",
            "99",
        ])
        .expect("clap parses scorecard subcommand");
        assert_eq!(parsed.seed, 99);
        match parsed.command {
            Some(Commands::Scorecard { years, out_dir }) => {
                assert_eq!(years, 100);
                assert_eq!(out_dir, PathBuf::from("custom_exports"));
            }
            other => panic!("Expected Scorecard command, got {:?}", other),
        }
    }

    #[test]
    fn cli_scorecard_defaults_to_100_years_and_exports_dir() {
        let parsed = Cli::try_parse_from(["canopyforge", "scorecard"])
            .expect("clap parses scorecard defaults");
        match parsed.command {
            Some(Commands::Scorecard { years, out_dir }) => {
                assert_eq!(years, 100);
                assert_eq!(out_dir, PathBuf::from("exports"));
            }
            other => panic!("Expected Scorecard command, got {:?}", other),
        }
    }

    #[test]
    fn cli_parses_simulate_hydrology_export_flags() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "simulate",
            "--years",
            "5",
            "--export-hydrology-csv",
            "hydro.csv",
            "--export-hydrology-json",
            "hydro.json",
        ])
        .expect("clap parses hydrology export flags");
        match parsed.command {
            Some(Commands::Simulate {
                years,
                export_hydrology_csv,
                export_hydrology_json,
                ..
            }) => {
                assert_eq!(years, 5);
                assert_eq!(export_hydrology_csv, Some(PathBuf::from("hydro.csv")));
                assert_eq!(export_hydrology_json, Some(PathBuf::from("hydro.json")));
            }
            other => panic!("Expected Simulate command, got {:?}", other),
        }
    }

    #[test]
    fn cli_parses_simulate_biodiversity_export_flags() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "simulate",
            "--years",
            "6",
            "--export-biodiversity-csv",
            "bio.csv",
            "--export-biodiversity-json",
            "bio.json",
        ])
        .expect("clap parses biodiversity export flags");
        match parsed.command {
            Some(Commands::Simulate {
                years,
                export_biodiversity_csv,
                export_biodiversity_json,
                ..
            }) => {
                assert_eq!(years, 6);
                assert_eq!(export_biodiversity_csv, Some(PathBuf::from("bio.csv")));
                assert_eq!(export_biodiversity_json, Some(PathBuf::from("bio.json")));
            }
            other => panic!("Expected Simulate command, got {:?}", other),
        }
    }

    #[test]
    fn cli_parses_simulate_fire_roi_export_flags() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "simulate",
            "--years",
            "7",
            "--export-fire-roi-csv",
            "fire_roi.csv",
            "--export-fire-roi-json",
            "fire_roi.json",
        ])
        .expect("clap parses fire ROI export flags");
        match parsed.command {
            Some(Commands::Simulate {
                years,
                export_fire_roi_csv,
                export_fire_roi_json,
                ..
            }) => {
                assert_eq!(years, 7);
                assert_eq!(export_fire_roi_csv, Some(PathBuf::from("fire_roi.csv")));
                assert_eq!(export_fire_roi_json, Some(PathBuf::from("fire_roi.json")));
            }
            other => panic!("Expected Simulate command, got {:?}", other),
        }
    }

    #[test]
    fn cli_parses_simulate_allometry_export_flags() {
        let parsed = Cli::try_parse_from([
            "canopyforge",
            "simulate",
            "--years",
            "8",
            "--export-allometry-csv",
            "allom.csv",
            "--export-allometry-json",
            "allom.json",
        ])
        .expect("clap parses allometry export flags");
        match parsed.command {
            Some(Commands::Simulate {
                years,
                export_allometry_csv,
                export_allometry_json,
                ..
            }) => {
                assert_eq!(years, 8);
                assert_eq!(export_allometry_csv, Some(PathBuf::from("allom.csv")));
                assert_eq!(export_allometry_json, Some(PathBuf::from("allom.json")));
            }
            other => panic!("Expected Simulate command, got {:?}", other),
        }
    }
}

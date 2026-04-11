mod bar_chart_studies_v1;
mod dashboard_hero_v1;
mod hero_cellular_automata_v1;
mod hero_code_graph_cathedral_v1;
mod hero_codebase_satellite_v1;
mod hero_context_diff_v1;
mod hero_graph_neighborhood_v1;
mod hero_human_model_correlated_v1;
mod hero_human_model_v1;
mod hero_llm_session_playback_v1;
mod hero_minimal_black_box_v1;
mod hero_model_context_budget_v1;
mod hero_noise_to_signal_v1;
mod hero_parse_pipeline_v1;
mod hero_professional_terminal_v1;
mod hero_repo_dissection_v1;
mod hero_static_analysis_dashboard_v1;
mod hero_symbol_lookup_v1;
mod operator_brief_v1;
mod page_sections_v1;
mod section_black_box_opens_v1;

use crate::ui::contracts::Prototype;

pub fn prototype_by_name(name: &str) -> Option<Box<dyn Prototype>> {
    match name {
        "bar_chart_studies_v1" => Some(Box::new(bar_chart_studies_v1::BarChartStudiesV1::new())),
        "dashboard_hero_v1" => Some(Box::new(dashboard_hero_v1::DashboardHeroV1::new())),
        "hero_cellular_automata_v1" => Some(Box::new(
            hero_cellular_automata_v1::HeroCellularAutomataV1::new(),
        )),
        "hero_codebase_satellite_v1" => Some(Box::new(
            hero_codebase_satellite_v1::HeroCodebaseSatelliteV1::new(),
        )),
        "hero_code_graph_cathedral_v1" => Some(Box::new(
            hero_code_graph_cathedral_v1::HeroCodeGraphCathedralV1::new(),
        )),
        "hero_context_diff_v1" => Some(Box::new(hero_context_diff_v1::HeroContextDiffV1::new())),
        "hero_graph_neighborhood_v1" => Some(Box::new(
            hero_graph_neighborhood_v1::HeroGraphNeighborhoodV1::new(),
        )),
        "hero_human_model_correlated_v1" => Some(Box::new(
            hero_human_model_correlated_v1::HeroHumanModelCorrelatedV1::new(),
        )),
        "hero_human_model_v1" => Some(Box::new(hero_human_model_v1::HeroHumanModelV1::new())),
        "hero_llm_session_playback_v1" => Some(Box::new(
            hero_llm_session_playback_v1::HeroLlmSessionPlaybackV1::new(),
        )),
        "hero_minimal_black_box_v1" => Some(Box::new(
            hero_minimal_black_box_v1::HeroMinimalBlackBoxV1::new(),
        )),
        "hero_model_context_budget_v1" => Some(Box::new(
            hero_model_context_budget_v1::HeroModelContextBudgetV1::new(),
        )),
        "hero_noise_to_signal_v1" => {
            Some(Box::new(hero_noise_to_signal_v1::HeroNoiseToSignalV1::new()))
        }
        "hero_parse_pipeline_v1" => {
            Some(Box::new(hero_parse_pipeline_v1::HeroParsePipelineV1::new()))
        }
        "hero_professional_terminal_v1" => Some(Box::new(
            hero_professional_terminal_v1::HeroProfessionalTerminalV1::new(),
        )),
        "hero_repo_dissection_v1" => Some(Box::new(
            hero_repo_dissection_v1::HeroRepoDissectionV1::new(),
        )),
        "hero_static_analysis_dashboard_v1" => Some(Box::new(
            hero_static_analysis_dashboard_v1::HeroStaticAnalysisDashboardV1::new(),
        )),
        "hero_symbol_lookup_v1" => Some(Box::new(hero_symbol_lookup_v1::HeroSymbolLookupV1::new())),
        "operator_brief_v1" => Some(Box::new(operator_brief_v1::OperatorBriefV1::new())),
        "page_sections_v1" => Some(Box::new(page_sections_v1::PageSectionsV1::new())),
        "section_black_box_opens_v1" => Some(Box::new(
            section_black_box_opens_v1::SectionBlackBoxOpensV1::new(),
        )),
        _ => None,
    }
}

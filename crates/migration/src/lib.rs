pub use sea_orm_migration::prelude::*;

mod m20260101_000001_extensions;
mod m20260101_000002_users;
mod m20260101_000003_auth_sessions;
mod m20260101_000004_library_user_access;
mod m20260101_000005_audit_log;
mod m20260201_000001_libraries;
mod m20260201_000002_series_issues;
mod m20260201_000003_progress_placeholder;
mod m20260301_000001_search_docs;
mod m20260507_000001_add_slugs;
mod m20260507_000002_user_language;
mod m20260512_000001_auth_session_id_token_hint;
mod m20260513_000001_app_passwords;
mod m20260513_000002_app_password_scopes;
mod m20260514_000001_app_settings;
mod m20260514_000002_series_volume_uniq;
mod m20260514_000003_cbl_list_cascade_saved_view;
mod m20260514_000004_user_sidebar_entries;
mod m20260515_000001_user_pages;
mod m20260515_000002_sidebar_entries_page_kind;
mod m20260515_000003_user_page_description;
mod m20260515_000004_sidebar_headers_spacers;
mod m20260516_000001_issues_content_hash_idx;
mod m20260518_000001_series_reading_direction;
mod m20260519_000001_drop_orphan_cbl_lists;
mod m20260520_000001_marker_kind_favorite;
mod m20260520_000002_user_default_page_animation;
mod m20260522_000001_progress_records_finished_at;
mod m20260522_000002_log_widgets;
mod m20260601_000001_user_reading_direction;
mod m20260801_000001_scanner_v1;
mod m20260901_000001_user_preferences;
mod m20260902_000001_thumbnail_state;
mod m20260903_000001_thumbnail_settings;
mod m20260904_000001_thumbnail_quality;
mod m20260910_000001_issue_user_edits;
mod m20260920_000001_scan_run_kind;
mod m20261001_000001_reading_sessions;
mod m20261101_000001_default_cover_solo;
mod m20261201_000001_series_overrides;
mod m20261202_000001_user_ratings;
mod m20261203_000001_metadata_junctions;
mod m20261204_000001_user_series_progress_view;
mod m20261205_000001_saved_views;
mod m20261206_000001_cbl_backend;
mod m20261207_000001_built_in_templates;
mod m20261208_000001_user_view_sidebar;
mod m20261209_000001_issue_comicinfo_count;
mod m20261209_000002_series_status_user_set;
mod m20261210_000001_scanner_perf_state;
mod m20261210_000002_remove_page_count_mismatch_health;
mod m20261211_000001_generate_page_thumbs_on_scan;
mod m20261212_000001_system_saved_views;
mod m20261212_000002_rail_dismissals;
mod m20261213_000001_view_pin_icon;
mod m20261214_000001_user_exclude_aggregates;
mod m20261215_000001_collections;
mod m20261215_000002_markers;
mod m20261215_000003_rename_unstarted_template;
mod m20261216_000001_user_show_marker_count;
mod m20261217_000001_marker_favorite_flag;
mod m20261217_000002_marker_tags;
mod m20261218_000001_people_search;
mod m20261219_000001_character_team_location_junctions;
mod m20261220_000001_opds_reorder_opt_outs;
mod m20261221_000001_opds_progress_glyphs;
mod m20261222_000001_user_max_rails_per_page;
mod m20261223_000001_person;
mod m20261224_000001_drop_stale_unstarted_templates;
mod m20261225_000001_credit_person_id;
mod m20261226_000001_progress_is_backfill;
mod m20261227_000001_hide_from_log;
mod m20261228_000001_metadata_providers_schema;
mod m20261229_000001_metadata_cache;
mod m20261230_000001_metadata_run_candidates;
mod m20261231_000001_archive_writeback_schema;
mod m20270101_000001_match_outcomes;
mod m20270102_000001_library_publisher_blacklist;
mod m20270103_000001_library_filename_inference_flags;
mod m20270104_000001_issue_cover_page_index;
mod m20270105_000001_library_auto_apply_strong_matches;
mod m20270106_000001_metadata_cache_schema_version;
mod m20270107_000001_archive_backup_retain_allow_zero;
mod m20270108_000001_archive_edit_schema;
mod m20270109_000001_series_auto_sync_opt_in;
mod m20270110_000001_drop_candidate_dismissed_at;
mod m20270111_000001_library_auto_convert_cbr_on_scan;
mod m20270112_000001_library_event_log;
mod m20270113_000001_scan_batch;
mod m20270114_000001_sidecar_presence;
mod m20270115_000001_metadata_batch;
mod m20270116_000001_password_reset_uses;
mod m20270117_000001_series_text_language;
mod m20270118_000001_issue_metadata_review_accepted;
mod m20270119_000001_series_provider_range;
mod m20270120_000001_audit_log_created_at_idx;
mod m20270121_000001_backfill_event_batch_id;
mod m20270122_000001_new_issues_rail;
mod m20270123_000001_drop_library_access_role;
mod m20270123_000001_metadata_cache_validators;
mod m20270124_000001_metadata_cover_hash;
mod m20270201_000001_progress_run;
mod m20270202_000001_writeback_hardening;
mod m20270211_000001_lazy_hash_import;
mod m20270212_000001_issue_duplicate_decision;
mod m20270215_000001_list_query_indexes;
mod m20270216_000001_retire_user_edited;
mod m20270218_000001_issue_cover_active_unique;
mod m20270220_000001_issue_page_overrides;
mod m20270304_000001_issue_saved_views;
mod m20270305_000001_entity_pages;
mod m20270307_000001_markers_user_series_kind_idx;
mod m20270402_000001_anchor_page_hash;
mod m20270405_000001_library_auto_convert_cb7_on_scan;
mod m20270501_000001_series_relationship;
mod m20270502_000001_relationship_suggestion;
mod m20270503_000001_relationship_suggestion_stale;
mod m20270504_000001_similar_series_rail;
mod m20270505_000001_relationship_taxonomy;
mod m20270506_000001_relationship_suggestion_scope;
mod m20270508_000001_series_external_relationship;
mod m20270601_000001_canonical_credit_roles;
mod m20270604_000001_page_hash_backfill_idx;
mod m20270606_000001_metadata_run_provider_status;
mod m20270607_000001_junction_ordinals;
mod m20270608_000001_series_named_specials;
mod m20270609_000001_series_named_specials_by_folder;
mod m20270610_000001_mylar_cvdb_genre_marker;
mod m20270611_000001_tagger_notes_ids;
mod m20270612_000001_entity_profile;
mod m20270613_000001_progress_unfinished_idx;
mod m20270614_000001_reverse_fk_indexes;
mod m20270615_000001_user_series_reader_prefs;
mod m20270616_000001_saved_view_groups;
mod m20271020_000001_builtin_views_wave2;
mod m20271020_000002_rename_recently_finished_issues;
mod m20271021_000001_user_issue_notes;
mod m20271024_000001_resolve_base_barcode_findings;
mod m20271026_000001_user_ui_prefs;
mod m20271031_000001_library_backup_stats;
mod m20271031_000001_user_reader_display_prefs;
mod m20271101_000001_library_auto_search_new_series;
mod m20271101_000002_marker_color_check;
mod m20271101_000003_specials_completeness_pref;
mod m20271102_000001_library_sidebar_default;
mod m20271103_000001_user_cover_stack_style;
mod m20271104_000001_onboarding_starter_lists;
mod m20271105_000001_user_effects;
mod m20271106_000001_email_change_requests;
mod m20271107_000001_app_password_lookup_digest;
mod m20271110_000001_new_in_series_rail;
mod m20271111_000001_series_rating_from_issues;
mod m20271111_000002_health_issue_scan_idx;
mod m20271112_000001_entity_list_indexes;
mod m20271113_000001_auth_session_refresh_grace;
mod m20271114_000001_issues_purge_keyset_idx;
mod m20271115_000001_view_group_nesting;
mod m20271116_000001_confirm_sweep_keyset_idx;
mod m20271117_000001_cbl_refresh_outcome;
mod m20271118_000001_release_calendar;
mod m20271119_000001_mylar_snapshot;
mod m20271120_000001_provider_range_reverse_idx;
mod m20271121_000001_upcoming_this_week_rail;
mod m20271122_000001_release_calendar_cover_tone;
mod m20271123_000001_issue_cover_tone;
mod m20271124_000001_reading_list_links;
mod m20271124_000002_reading_list_link_skips;
mod m20271124_000003_reading_list_breaks;
mod m20271124_000004_collection_list_entries;
mod m20271126_000001_link_skips_link_index;
mod m20271127_000001_mylar_add_requests;
mod m20271127_000002_issue_damaged_pages;
mod m20271227_000001_reader_page_line;

/// The series-rating migration's frozen ladder and statement, exposed so
/// the server's tests can check they agree with the runtime derivation.
pub use m20271111_000001_series_rating_from_issues::{
    AGE_RATING_ALIASES, AGE_RATING_LADDER, provisional_declared_sql,
    recompute_all_series_age_ratings_sql,
};

#[derive(Debug)]
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260101_000001_extensions::Migration),
            Box::new(m20260101_000002_users::Migration),
            Box::new(m20260101_000003_auth_sessions::Migration),
            Box::new(m20260101_000004_library_user_access::Migration),
            Box::new(m20260101_000005_audit_log::Migration),
            Box::new(m20260201_000001_libraries::Migration),
            Box::new(m20260201_000002_series_issues::Migration),
            Box::new(m20260201_000003_progress_placeholder::Migration),
            Box::new(m20260301_000001_search_docs::Migration),
            Box::new(m20260601_000001_user_reading_direction::Migration),
            Box::new(m20260801_000001_scanner_v1::Migration),
            Box::new(m20260901_000001_user_preferences::Migration),
            Box::new(m20260902_000001_thumbnail_state::Migration),
            Box::new(m20260903_000001_thumbnail_settings::Migration),
            Box::new(m20260904_000001_thumbnail_quality::Migration),
            Box::new(m20260910_000001_issue_user_edits::Migration),
            Box::new(m20260920_000001_scan_run_kind::Migration),
            Box::new(m20261001_000001_reading_sessions::Migration),
            Box::new(m20261101_000001_default_cover_solo::Migration),
            Box::new(m20260507_000001_add_slugs::Migration),
            Box::new(m20260507_000002_user_language::Migration),
            Box::new(m20261201_000001_series_overrides::Migration),
            Box::new(m20261202_000001_user_ratings::Migration),
            Box::new(m20261203_000001_metadata_junctions::Migration),
            Box::new(m20261204_000001_user_series_progress_view::Migration),
            Box::new(m20261205_000001_saved_views::Migration),
            Box::new(m20261206_000001_cbl_backend::Migration),
            Box::new(m20261207_000001_built_in_templates::Migration),
            Box::new(m20261208_000001_user_view_sidebar::Migration),
            Box::new(m20261209_000001_issue_comicinfo_count::Migration),
            Box::new(m20261209_000002_series_status_user_set::Migration),
            Box::new(m20261210_000001_scanner_perf_state::Migration),
            Box::new(m20261210_000002_remove_page_count_mismatch_health::Migration),
            Box::new(m20261211_000001_generate_page_thumbs_on_scan::Migration),
            Box::new(m20261212_000001_system_saved_views::Migration),
            Box::new(m20261212_000002_rail_dismissals::Migration),
            Box::new(m20261213_000001_view_pin_icon::Migration),
            Box::new(m20261214_000001_user_exclude_aggregates::Migration),
            Box::new(m20261215_000001_collections::Migration),
            Box::new(m20261215_000002_markers::Migration),
            Box::new(m20261215_000003_rename_unstarted_template::Migration),
            Box::new(m20261216_000001_user_show_marker_count::Migration),
            Box::new(m20261217_000001_marker_favorite_flag::Migration),
            Box::new(m20261217_000002_marker_tags::Migration),
            Box::new(m20261218_000001_people_search::Migration),
            Box::new(m20260512_000001_auth_session_id_token_hint::Migration),
            Box::new(m20260513_000001_app_passwords::Migration),
            Box::new(m20260513_000002_app_password_scopes::Migration),
            Box::new(m20260514_000001_app_settings::Migration),
            Box::new(m20260514_000002_series_volume_uniq::Migration),
            Box::new(m20260514_000003_cbl_list_cascade_saved_view::Migration),
            Box::new(m20260514_000004_user_sidebar_entries::Migration),
            Box::new(m20260515_000001_user_pages::Migration),
            Box::new(m20260515_000002_sidebar_entries_page_kind::Migration),
            Box::new(m20260515_000003_user_page_description::Migration),
            Box::new(m20260515_000004_sidebar_headers_spacers::Migration),
            Box::new(m20260516_000001_issues_content_hash_idx::Migration),
            Box::new(m20260518_000001_series_reading_direction::Migration),
            Box::new(m20261219_000001_character_team_location_junctions::Migration),
            Box::new(m20261220_000001_opds_reorder_opt_outs::Migration),
            Box::new(m20261221_000001_opds_progress_glyphs::Migration),
            Box::new(m20260519_000001_drop_orphan_cbl_lists::Migration),
            Box::new(m20260520_000001_marker_kind_favorite::Migration),
            Box::new(m20260520_000002_user_default_page_animation::Migration),
            Box::new(m20260522_000001_progress_records_finished_at::Migration),
            Box::new(m20260522_000002_log_widgets::Migration),
            Box::new(m20261222_000001_user_max_rails_per_page::Migration),
            Box::new(m20261223_000001_person::Migration),
            Box::new(m20261224_000001_drop_stale_unstarted_templates::Migration),
            Box::new(m20261225_000001_credit_person_id::Migration),
            Box::new(m20261226_000001_progress_is_backfill::Migration),
            Box::new(m20261227_000001_hide_from_log::Migration),
            Box::new(m20261228_000001_metadata_providers_schema::Migration),
            Box::new(m20261229_000001_metadata_cache::Migration),
            Box::new(m20261230_000001_metadata_run_candidates::Migration),
            Box::new(m20261231_000001_archive_writeback_schema::Migration),
            Box::new(m20270101_000001_match_outcomes::Migration),
            Box::new(m20270102_000001_library_publisher_blacklist::Migration),
            Box::new(m20270103_000001_library_filename_inference_flags::Migration),
            Box::new(m20270104_000001_issue_cover_page_index::Migration),
            Box::new(m20270105_000001_library_auto_apply_strong_matches::Migration),
            Box::new(m20270106_000001_metadata_cache_schema_version::Migration),
            Box::new(m20270107_000001_archive_backup_retain_allow_zero::Migration),
            Box::new(m20270108_000001_archive_edit_schema::Migration),
            Box::new(m20270109_000001_series_auto_sync_opt_in::Migration),
            Box::new(m20270110_000001_drop_candidate_dismissed_at::Migration),
            Box::new(m20270111_000001_library_auto_convert_cbr_on_scan::Migration),
            Box::new(m20270112_000001_library_event_log::Migration),
            Box::new(m20270113_000001_scan_batch::Migration),
            Box::new(m20270114_000001_sidecar_presence::Migration),
            Box::new(m20270115_000001_metadata_batch::Migration),
            Box::new(m20270116_000001_password_reset_uses::Migration),
            Box::new(m20270117_000001_series_text_language::Migration),
            Box::new(m20270118_000001_issue_metadata_review_accepted::Migration),
            Box::new(m20270119_000001_series_provider_range::Migration),
            Box::new(m20270120_000001_audit_log_created_at_idx::Migration),
            Box::new(m20270121_000001_backfill_event_batch_id::Migration),
            Box::new(m20270122_000001_new_issues_rail::Migration),
            Box::new(m20270123_000001_drop_library_access_role::Migration),
            Box::new(m20270123_000001_metadata_cache_validators::Migration),
            Box::new(m20270124_000001_metadata_cover_hash::Migration),
            Box::new(m20270201_000001_progress_run::Migration),
            Box::new(m20270202_000001_writeback_hardening::Migration),
            Box::new(m20270212_000001_issue_duplicate_decision::Migration),
            Box::new(m20270216_000001_retire_user_edited::Migration),
            Box::new(m20270211_000001_lazy_hash_import::Migration),
            Box::new(m20270215_000001_list_query_indexes::Migration),
            Box::new(m20270218_000001_issue_cover_active_unique::Migration),
            Box::new(m20270220_000001_issue_page_overrides::Migration),
            Box::new(m20270304_000001_issue_saved_views::Migration),
            Box::new(m20270305_000001_entity_pages::Migration),
            Box::new(m20270307_000001_markers_user_series_kind_idx::Migration),
            Box::new(m20270402_000001_anchor_page_hash::Migration),
            Box::new(m20270405_000001_library_auto_convert_cb7_on_scan::Migration),
            Box::new(m20270501_000001_series_relationship::Migration),
            Box::new(m20270502_000001_relationship_suggestion::Migration),
            Box::new(m20270503_000001_relationship_suggestion_stale::Migration),
            Box::new(m20270504_000001_similar_series_rail::Migration),
            Box::new(m20270505_000001_relationship_taxonomy::Migration),
            Box::new(m20270506_000001_relationship_suggestion_scope::Migration),
            Box::new(m20270508_000001_series_external_relationship::Migration),
            Box::new(m20270601_000001_canonical_credit_roles::Migration),
            Box::new(m20270604_000001_page_hash_backfill_idx::Migration),
            Box::new(m20270606_000001_metadata_run_provider_status::Migration),
            Box::new(m20270607_000001_junction_ordinals::Migration),
            Box::new(m20270608_000001_series_named_specials::Migration),
            Box::new(m20270609_000001_series_named_specials_by_folder::Migration),
            Box::new(m20270610_000001_mylar_cvdb_genre_marker::Migration),
            Box::new(m20270611_000001_tagger_notes_ids::Migration),
            Box::new(m20270612_000001_entity_profile::Migration),
            Box::new(m20270613_000001_progress_unfinished_idx::Migration),
            Box::new(m20270614_000001_reverse_fk_indexes::Migration),
            Box::new(m20270615_000001_user_series_reader_prefs::Migration),
            Box::new(m20270616_000001_saved_view_groups::Migration),
            Box::new(m20271020_000001_builtin_views_wave2::Migration),
            Box::new(m20271020_000002_rename_recently_finished_issues::Migration),
            Box::new(m20271021_000001_user_issue_notes::Migration),
            Box::new(m20271024_000001_resolve_base_barcode_findings::Migration),
            Box::new(m20271026_000001_user_ui_prefs::Migration),
            Box::new(m20271031_000001_library_backup_stats::Migration),
            Box::new(m20271031_000001_user_reader_display_prefs::Migration),
            Box::new(m20271101_000001_library_auto_search_new_series::Migration),
            Box::new(m20271101_000002_marker_color_check::Migration),
            Box::new(m20271101_000003_specials_completeness_pref::Migration),
            Box::new(m20271102_000001_library_sidebar_default::Migration),
            Box::new(m20271103_000001_user_cover_stack_style::Migration),
            Box::new(m20271104_000001_onboarding_starter_lists::Migration),
            Box::new(m20271105_000001_user_effects::Migration),
            Box::new(m20271106_000001_email_change_requests::Migration),
            Box::new(m20271107_000001_app_password_lookup_digest::Migration),
            Box::new(m20271110_000001_new_in_series_rail::Migration),
            Box::new(m20271111_000001_series_rating_from_issues::Migration),
            Box::new(m20271111_000002_health_issue_scan_idx::Migration),
            Box::new(m20271112_000001_entity_list_indexes::Migration),
            Box::new(m20271113_000001_auth_session_refresh_grace::Migration),
            Box::new(m20271114_000001_issues_purge_keyset_idx::Migration),
            Box::new(m20271115_000001_view_group_nesting::Migration),
            Box::new(m20271116_000001_confirm_sweep_keyset_idx::Migration),
            Box::new(m20271117_000001_cbl_refresh_outcome::Migration),
            Box::new(m20271118_000001_release_calendar::Migration),
            Box::new(m20271119_000001_mylar_snapshot::Migration),
            Box::new(m20271120_000001_provider_range_reverse_idx::Migration),
            Box::new(m20271121_000001_upcoming_this_week_rail::Migration),
            Box::new(m20271122_000001_release_calendar_cover_tone::Migration),
            Box::new(m20271123_000001_issue_cover_tone::Migration),
            Box::new(m20271124_000001_reading_list_links::Migration),
            Box::new(m20271124_000002_reading_list_link_skips::Migration),
            Box::new(m20271124_000003_reading_list_breaks::Migration),
            Box::new(m20271124_000004_collection_list_entries::Migration),
            Box::new(m20271126_000001_link_skips_link_index::Migration),
            Box::new(m20271127_000001_mylar_add_requests::Migration),
            Box::new(m20271127_000002_issue_damaged_pages::Migration),
            Box::new(m20271227_000001_reader_page_line::Migration),
        ]
    }
}

#[cfg(test)]
mod tests {
    /// Guards against out-of-order `mod m<timestamp>` declarations at the
    /// top of this file. We don't enforce this on `Migrator::migrations()`
    /// because that vec's order is intentionally non-chronological — some
    /// migrations were inserted out-of-band and must run after later ones.
    /// The `mod` block, however, is a flat alphabetical list and a B-class
    /// gate failure (cargo fmt --check) caught the last time it drifted.
    #[test]
    fn migration_mod_declarations_are_sorted() {
        let src = include_str!("lib.rs");
        let mods: Vec<&str> = src
            .lines()
            .filter_map(|l| l.strip_prefix("mod "))
            .filter_map(|l| l.strip_suffix(';'))
            .filter(|l| l.starts_with("m2"))
            .collect();
        for w in mods.windows(2) {
            assert!(
                w[0] < w[1],
                "migration mod declarations out of order: `{}` precedes `{}`",
                w[0],
                w[1],
            );
        }
    }
}

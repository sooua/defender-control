//! State decisions for Defender Control, with no Windows API calls.
//!
//! The window and the registry code both ask these functions whether a toggle,
//! a backup, or a Windows Update change actually landed. Returning from a
//! system call is not success.

/// `en` / `zh` / `ja` / `ko`, matching the UI language codes.
pub fn localize_service_field<'a>(lang: &str, value: &'a str) -> &'a str {
    let translated = match (lang, value) {
        ("zh", "Running") => Some("运行"),
        ("zh", "Stopped") => Some("已停止"),
        ("zh", "Start Pending") => Some("正在启动"),
        ("zh", "Stop Pending") => Some("正在停止"),
        ("zh", "Paused") => Some("已暂停"),
        ("zh", "Auto") => Some("自动"),
        ("zh", "Manual") => Some("手动"),
        ("zh", "Disabled") => Some("禁用"),
        ("zh", "Boot") => Some("引导"),
        ("zh", "System") => Some("系统"),
        ("zh", "Unknown") | ("zh", "N/A") => Some("未知"),
        ("ja", "Running") => Some("実行中"),
        ("ja", "Stopped") => Some("停止"),
        ("ja", "Start Pending") => Some("開始待ち"),
        ("ja", "Stop Pending") => Some("停止待ち"),
        ("ja", "Paused") => Some("一時停止"),
        ("ja", "Auto") => Some("自動"),
        ("ja", "Manual") => Some("手動"),
        ("ja", "Disabled") => Some("無効"),
        ("ja", "Boot") => Some("ブート"),
        ("ja", "System") => Some("システム"),
        ("ja", "Unknown") | ("ja", "N/A") => Some("不明"),
        ("ko", "Running") => Some("실행"),
        ("ko", "Stopped") => Some("중지"),
        ("ko", "Start Pending") => Some("시작 중"),
        ("ko", "Stop Pending") => Some("중지 중"),
        ("ko", "Paused") => Some("일시 중지"),
        ("ko", "Auto") => Some("자동"),
        ("ko", "Manual") => Some("수동"),
        ("ko", "Disabled") => Some("꺼짐"),
        ("ko", "Boot") => Some("부팅"),
        ("ko", "System") => Some("시스템"),
        ("ko", "Unknown") | ("ko", "N/A") => Some("알 수 없음"),
        _ => None,
    };
    translated.unwrap_or(value)
}

/// Case-insensitive exact match of a NUL-terminated UTF-16 image name.
pub fn exe_name_matches(sz: &[u16], target: &str) -> bool {
    let end = sz.iter().position(|&c| c == 0).unwrap_or(sz.len());
    String::from_utf16_lossy(&sz[..end]).eq_ignore_ascii_case(target)
}

/// Quoted command line stored in the logon task.
pub fn watch_task_command(exe: &str) -> String {
    format!("\"{}\" --watch", exe.replace('"', ""))
}

/// True when a queried task list matches the state the user just asked for.
pub fn watch_reached(want_installed: bool, queried_installed: bool) -> bool {
    want_installed == queried_installed
}

/// `schtasks /Query /TN` exits 0 only when that exact task exists.
/// Its stdout is UTF-16 on a pipe and the OEM code page on a console, so a
/// UTF-8 parse of the body cannot decide whether the task is installed.
pub fn watch_query_found(exit_ok: bool) -> bool {
    exit_ok
}

/// Stored watch choice. Missing or unrecognized text keeps the historical
/// default: install the logon task after a successful disable.
pub fn watch_pref_from_text(text: &str) -> bool {
    !matches!(text.trim(), "0" | "false" | "off" | "no")
}

pub fn watch_pref_text(install: bool) -> &'static str {
    if install {
        "1"
    } else {
        "0"
    }
}

/// After a confirmed disable, the checkbox is the desired watch state.
/// A failed disable must not install or remove the task.
pub fn watch_after_disable(want_installed: bool, disable_succeeded: bool) -> Option<bool> {
    if disable_succeeded {
        Some(want_installed)
    } else {
        None
    }
}

/// More-menu changes wait until we know the machine state, and until the
/// current operation has finished.
pub fn menu_actions_enabled(busy: bool, has_snapshot: bool) -> bool {
    !busy && has_snapshot
}

/// What the line under the status heading should explain.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusHint {
    /// An operation already wrote a step or a result.
    Activity,
    /// No status has arrived yet.
    Reading,
    /// Real-time and antivirus disagree.
    Partial,
    /// The heading already says the whole state.
    Quiet,
}

pub fn status_hint(overall: Option<&str>, activity_empty: bool) -> StatusHint {
    if !activity_empty {
        StatusHint::Activity
    } else if overall.is_none() {
        StatusHint::Reading
    } else if overall == Some("Partial") {
        StatusHint::Partial
    } else {
        StatusHint::Quiet
    }
}

/// Overall label. "Protected" is only both real-time and antivirus.
pub fn overall_status(realtime_on: bool, antivirus_on: bool) -> &'static str {
    if !realtime_on && !antivirus_on {
        "Disabled"
    } else if realtime_on && antivirus_on {
        "Protected"
    } else {
        "Partial"
    }
}

/// A toggle succeeded only when both protections match the requested end state.
pub fn toggle_succeeded(enabling: bool, realtime_on: bool, antivirus_on: bool) -> bool {
    if enabling {
        realtime_on && antivirus_on
    } else {
        !realtime_on && !antivirus_on
    }
}

/// Combine registry policy, an optional PowerShell reading, and the WinDefend
/// start type. A missing PowerShell reading must not invent "on" when the
/// service is disabled. Registry policy wins over a stale PowerShell reading.
pub fn protection_on(registry_disabled: bool, ps_on: Option<bool>, service_disabled: bool) -> bool {
    if registry_disabled {
        return false;
    }
    match ps_on {
        Some(on) => on,
        None => !service_disabled,
    }
}

/// Snapshot the live config only while Defender is not already fully off.
/// A second disable must not replace the pre-disable backup with the
/// suppressed registry.
pub fn should_capture_backup(realtime_on: bool, antivirus_on: bool) -> bool {
    realtime_on || antivirus_on
}

/// Backup file order. Paths in `defender.rs` follow this same order.
/// `wscsvc` is not here: disable sets it to 4, and enable must put back the default.
pub const BACKUP_IDS: [&str; 8] = [
    "def_local",
    "def_policy",
    "windefend",
    "wdfilter",
    "wdnisdrv",
    "wdnissvc",
    "wdboot",
    "sechealth",
];

/// `flags` follows [`BACKUP_IDS`]. Policy may be absent. The local Defender
/// key and WinDefend are required.
pub fn essential_registry_ok(flags: &[bool]) -> bool {
    backup_imported(flags, "def_local") && backup_imported(flags, "windefend")
}

fn backup_imported(flags: &[bool], id: &str) -> bool {
    BACKUP_IDS
        .iter()
        .position(|slot| *slot == id)
        .and_then(|index| flags.get(index).copied())
        .unwrap_or(false)
}

/// Which backup flag belongs to this service or driver. `None` means the
/// live `Start` value was written by disable and is not a restored setting.
pub fn service_backup_slot(name: &str) -> Option<usize> {
    let id = match name {
        "WinDefend" => "windefend",
        "WdFilter" => "wdfilter",
        "WdNisDrv" => "wdnisdrv",
        "WdNisSvc" => "wdnissvc",
        "WdBoot" => "wdboot",
        "SecurityHealthService" => "sechealth",
        _ => return None,
    };
    BACKUP_IDS.iter().position(|slot| *slot == id)
}

/// Start type to apply on enable. A live value counts only when this
/// service's own backup was imported. Otherwise disable's `Start=4` would
/// be written back and the service could not start.
pub fn start_to_apply(own_backup_imported: bool, live: Option<u32>, default_start: u32) -> u32 {
    if own_backup_imported {
        resolved_start(live, default_start)
    } else {
        default_start
    }
}

/// When the essential backup was imported, do not paint built-in defaults
/// over it. Defaults are only the fallback for a missing backup.
pub fn apply_builtin_enable_defaults(backup_restored: bool) -> bool {
    !backup_restored
}

/// Service `Start` to hand to the SCM. An imported value in 0..=4 is the
/// user's previous setting; anything else falls back to the known default.
pub fn resolved_start(restored: Option<u32>, default_start: u32) -> u32 {
    match restored {
        Some(value) if value <= 4 => value,
        _ => default_start,
    }
}

/// Newer status reads win. An older in-flight read must not overwrite them.
pub fn snapshot_is_newer(incoming: u32, stored: u32) -> bool {
    incoming > stored
}

/// Update services, in the order their default start types are listed.
#[cfg_attr(not(windows), allow(dead_code))]
pub const WU_SERVICES: [&str; 6] = [
    "wuauserv",
    "UsoSvc",
    "uhssvc",
    "WaaSMedicSvc",
    "BITS",
    "DoSvc",
];

/// Win10/11 defaults: UsoSvc automatic, the rest demand-start.
pub const WU_DEFAULT_STARTS: [u32; 6] = [3, 2, 3, 3, 3, 3];

#[cfg_attr(not(windows), allow(dead_code))]
pub const DEFENDER_SERVICE_DEFAULTS: [(&str, u32); 4] = [
    ("wscsvc", 2),
    ("SecurityHealthService", 2),
    ("WinDefend", 2),
    ("WdNisSvc", 3),
];

#[cfg_attr(not(windows), allow(dead_code))]
pub const DEFENDER_DRIVER_DEFAULTS: [(&str, u32); 3] =
    [("WdFilter", 0), ("WdBoot", 0), ("WdNisDrv", 3)];

/// Disable stuck when every present service is Start=4, the two core
/// services exist, and both AU policy values are set. A missing optional
/// service (index >= 2) does not fail the check.
pub fn wu_disable_holds(
    starts: &[Option<u32>],
    no_auto_update: Option<u32>,
    au_options: Option<u32>,
) -> bool {
    if no_auto_update != Some(1) || au_options != Some(1) || starts.len() < 2 {
        return false;
    }
    let required = starts[0] == Some(4) && starts[1] == Some(4);
    let rest_ok = starts
        .iter()
        .skip(2)
        .all(|start| start.is_none() || *start == Some(4));
    required && rest_ok
}

/// Enable stuck when policy values are gone and present services are back on
/// their default start types. Missing optional services are allowed.
pub fn wu_enable_holds(
    starts: &[Option<u32>],
    defaults: &[u32],
    no_auto_update: Option<u32>,
    au_options: Option<u32>,
) -> bool {
    if no_auto_update.is_some()
        || au_options.is_some()
        || starts.len() != defaults.len()
        || starts.len() < 2
    {
        return false;
    }
    starts
        .iter()
        .zip(defaults)
        .enumerate()
        .all(|(index, (got, expected))| {
            if index < 2 {
                *got == Some(*expected)
            } else {
                got.is_none() || *got == Some(*expected)
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_requires_both_realtime_and_antivirus() {
        assert_eq!(overall_status(true, true), "Protected");
        assert_eq!(overall_status(true, false), "Partial");
        assert_eq!(overall_status(false, true), "Partial");
        assert_eq!(overall_status(false, false), "Disabled");
    }

    #[test]
    fn enable_is_not_success_when_only_one_protection_returns() {
        assert!(toggle_succeeded(true, true, true));
        assert!(!toggle_succeeded(true, true, false));
        assert!(!toggle_succeeded(true, false, true));
        assert!(toggle_succeeded(false, false, false));
        assert!(!toggle_succeeded(false, true, false));
        assert!(!toggle_succeeded(false, false, true));
    }

    #[test]
    fn powershell_silence_does_not_report_a_disabled_service_as_on() {
        assert!(!protection_on(false, None, true));
        assert!(protection_on(false, None, false));
        assert!(!protection_on(true, Some(true), false));
        assert!(protection_on(false, Some(true), true));
        assert!(!protection_on(false, Some(false), false));
    }

    #[test]
    fn second_disable_does_not_snapshot_the_suppressed_config() {
        assert!(!should_capture_backup(false, false));
        assert!(should_capture_backup(true, false));
        assert!(should_capture_backup(false, true));
        assert!(should_capture_backup(true, true));
    }

    #[test]
    fn backup_requires_the_local_defender_key_and_windefend() {
        assert!(essential_registry_ok(&[true, false, true]));
        assert!(!essential_registry_ok(&[true, true, false]));
        assert!(!essential_registry_ok(&[false, true, true]));
        assert!(!essential_registry_ok(&[true, true]));
    }

    #[test]
    fn restored_backup_is_not_overwritten_by_builtin_defaults() {
        assert!(!apply_builtin_enable_defaults(true));
        assert!(apply_builtin_enable_defaults(false));
        assert_eq!(resolved_start(Some(3), 2), 3);
        assert_eq!(resolved_start(Some(0), 2), 0);
        assert_eq!(resolved_start(Some(4), 2), 4);
        assert_eq!(resolved_start(None, 2), 2);
        assert_eq!(resolved_start(Some(9), 2), 2);
    }

    #[test]
    fn an_older_status_read_cannot_replace_a_newer_one() {
        assert!(snapshot_is_newer(1, 0));
        assert!(snapshot_is_newer(3, 2));
        assert!(!snapshot_is_newer(1, 2));
        assert!(!snapshot_is_newer(2, 2));
    }

    #[test]
    fn windows_update_success_requires_the_observed_state() {
        let disabled = [Some(4u32); 6];
        assert!(wu_disable_holds(&disabled, Some(1), Some(1)));
        let mut one_left_running = disabled;
        one_left_running[0] = Some(3);
        assert!(!wu_disable_holds(&one_left_running, Some(1), Some(1)));
        assert!(!wu_disable_holds(&disabled, None, Some(1)));
        assert!(!wu_disable_holds(&disabled, Some(1), None));

        let mut optional_missing = disabled;
        optional_missing[4] = None;
        assert!(wu_disable_holds(&optional_missing, Some(1), Some(1)));
        optional_missing[0] = None;
        assert!(!wu_disable_holds(&optional_missing, Some(1), Some(1)));

        let defaults = WU_DEFAULT_STARTS.map(Some);
        assert!(wu_enable_holds(&defaults, &WU_DEFAULT_STARTS, None, None));
        assert!(!wu_enable_holds(
            &defaults,
            &WU_DEFAULT_STARTS,
            Some(1),
            None
        ));
        let mut uso_still_disabled = defaults;
        uso_still_disabled[1] = Some(4);
        assert!(!wu_enable_holds(
            &uso_still_disabled,
            &WU_DEFAULT_STARTS,
            None,
            None
        ));
        let mut bits_missing = defaults;
        bits_missing[4] = None;
        assert!(wu_enable_holds(
            &bits_missing,
            &WU_DEFAULT_STARTS,
            None,
            None
        ));
    }

    #[test]
    fn process_match_is_case_insensitive_and_not_a_prefix() {
        let mixed: Vec<u16> = "Winlogon.exe"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        assert!(exe_name_matches(&mixed, "winlogon.exe"));
        let extra: Vec<u16> = "winlogon.exe.extra"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        assert!(!exe_name_matches(&extra, "winlogon.exe"));
        let mut padded = mixed.clone();
        padded.extend_from_slice(&[0, 0, 0]);
        assert!(exe_name_matches(&padded, "winlogon.exe"));
    }

    #[test]
    fn watch_command_quotes_a_path_that_contains_spaces() {
        assert_eq!(
            watch_task_command(r"C:\Program Files\defender-control.exe"),
            r#""C:\Program Files\defender-control.exe" --watch"#
        );
        assert!(watch_reached(true, true));
        assert!(!watch_reached(true, false));
        assert!(watch_reached(false, false));
        assert!(watch_query_found(true));
        assert!(!watch_query_found(false));
    }

    #[test]
    fn disable_confirmation_remembers_whether_to_install_the_watch() {
        assert!(watch_pref_from_text(""));
        assert!(watch_pref_from_text("1"));
        assert!(watch_pref_from_text("yes"));
        assert!(!watch_pref_from_text("0"));
        assert!(!watch_pref_from_text(" false "));
        assert!(!watch_pref_from_text("off"));
        assert!(!watch_pref_from_text("no"));
        assert_eq!(watch_pref_text(true), "1");
        assert_eq!(watch_pref_text(false), "0");
        assert_eq!(watch_after_disable(true, true), Some(true));
        assert_eq!(watch_after_disable(false, true), Some(false));
        assert_eq!(watch_after_disable(true, false), None);
    }

    #[test]
    fn changes_wait_for_a_status_and_an_idle_window() {
        assert!(!menu_actions_enabled(true, true));
        assert!(!menu_actions_enabled(false, false));
        assert!(menu_actions_enabled(false, true));
    }

    #[test]
    fn the_status_line_distinguishes_loading_from_a_partial_read() {
        assert_eq!(status_hint(None, true), StatusHint::Reading);
        assert_eq!(status_hint(Some("Partial"), true), StatusHint::Partial);
        assert_eq!(status_hint(Some("Protected"), true), StatusHint::Quiet);
        assert_eq!(status_hint(Some("Disabled"), true), StatusHint::Quiet);
        assert_eq!(status_hint(Some("Partial"), false), StatusHint::Activity);
    }

    #[test]
    fn enable_uses_defaults_for_services_whose_backup_was_not_imported() {
        // local + policy + WinDefend imported; drivers, WdNisSvc, and
        // SecurityHealthService were not. wscsvc is never backed up.
        let flags = [true, true, true, false, false, false, false, false];
        assert!(service_backup_slot("wscsvc").is_none());
        assert_eq!(
            start_to_apply(false, Some(4), 2),
            2,
            "disabled live Start is not the previous setting"
        );
        assert_eq!(
            start_to_apply(
                service_backup_slot("WdFilter").is_some_and(|i| flags[i]),
                Some(4),
                0
            ),
            0
        );
        assert_eq!(
            start_to_apply(
                service_backup_slot("SecurityHealthService").is_some_and(|i| flags[i]),
                Some(4),
                2
            ),
            2
        );
        assert_eq!(
            start_to_apply(
                service_backup_slot("WinDefend").is_some_and(|i| flags[i]),
                Some(3),
                2
            ),
            3
        );
        let all = [true; 8];
        assert_eq!(
            start_to_apply(
                service_backup_slot("WdNisDrv").is_some_and(|i| all[i]),
                Some(4),
                3
            ),
            4,
            "an imported Start of 4 is the user's previous setting"
        );
    }

    #[test]
    fn service_words_follow_the_ui_language() {
        assert_eq!(localize_service_field("zh", "Running"), "运行");
        assert_eq!(localize_service_field("zh", "Disabled"), "禁用");
        assert_eq!(localize_service_field("ja", "Auto"), "自動");
        assert_eq!(localize_service_field("ko", "Stopped"), "중지");
        assert_eq!(localize_service_field("en", "Running"), "Running");
        assert_eq!(
            localize_service_field("zh", "Continue Pending"),
            "Continue Pending"
        );
    }
}

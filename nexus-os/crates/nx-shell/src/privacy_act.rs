//! Minimal privacy on the island. Dry-run first. APPLY is the only write.
//!
//! Minimal is telemetry services, AllowTelemetry, and activity history.
//! The journal records the previous value before each change.

use nx_privacy::{DryRunReport, PrivacyDepth, PrivacyShield};

/// What the island button is allowed to write.
/// Chosen is the stricter telemetry set. It is not app removal, and it does
/// not change camera or microphone consent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShieldDepth {
    Minimal,
    Chosen,
    /// Widgets button and OneDrive sync. Needs a second APPLY tap.
    Advanced,
}

impl ShieldDepth {
    pub fn label(self) -> &'static str {
        match self {
            ShieldDepth::Minimal => "Minimal",
            ShieldDepth::Chosen => "Chosen",
            ShieldDepth::Advanced => "Advanced",
        }
    }

    pub fn banner(self) -> &'static str {
        match self {
            ShieldDepth::Minimal => {
                "Minimal: telemetry service, AllowTelemetry, and activity history."
            }
            ShieldDepth::Chosen => {
                "Chosen: telemetry, tasks, ads, Copilot, Recall, and hosts. No apps are removed."
            }
            ShieldDepth::Advanced => {
                "Advanced: hides the Widgets button and stops OneDrive sync. Files stay. No apps are removed."
            }
        }
    }

    fn depth(self) -> PrivacyDepth {
        match self {
            ShieldDepth::Minimal => PrivacyDepth::Minimal,
            ShieldDepth::Chosen => PrivacyDepth::Telemetry,
            ShieldDepth::Advanced => PrivacyDepth::Advanced,
        }
    }
}

/// Advanced writes only after a second tap. The first tap is the confirm.
pub fn needs_second_confirm(depth: ShieldDepth) -> bool {
    matches!(depth, ShieldDepth::Advanced)
}

pub struct ShieldPreview {
    pub summary: String,
    pub changes: usize,
}

pub fn format_preview(report: &DryRunReport) -> ShieldPreview {
    let mut lines = vec![format!(
        "{} to change, {} already set.",
        report.effective_changes, report.noops
    )];
    let changing: Vec<_> = report.diffs.iter().filter(|diff| diff.would_change).collect();
    for diff in changing.iter().take(6) {
        lines.push(format!("· {}", diff.description));
    }
    if changing.len() > 6 {
        lines.push(format!("· {} more", changing.len() - 6));
    }
    if report.effective_changes == 0 {
        lines.push("This set is already in place.".into());
    } else {
        lines.push("Tap APPLY to write these. The journal keeps the old values.".into());
    }
    ShieldPreview {
        changes: report.effective_changes,
        summary: lines.join("\n"),
    }
}

pub fn preview(depth: ShieldDepth) -> Result<ShieldPreview, String> {
    #[cfg(windows)]
    {
        let shield = PrivacyShield::default();
        let backend = nx_privacy::WindowsSystem::new();
        let plan = shield
            .plan_depth(depth.depth(), &backend)
            .map_err(|e| clip(e.to_string()))?;
        let report = plan.dry_run(&backend).map_err(|e| clip(e.to_string()))?;
        let mut preview = format_preview(&report);
        preview.summary = format!("{}\n{}", depth.banner(), preview.summary);
        Ok(preview)
    }
    #[cfg(not(windows))]
    {
        let _ = depth;
        Err("Privacy apply runs on Windows.".into())
    }
}

pub fn apply(depth: ShieldDepth) -> Result<String, String> {
    #[cfg(windows)]
    {
        let shield = PrivacyShield::default();
        let mut backend = nx_privacy::WindowsSystem::new();
        let plan = shield
            .plan_depth(depth.depth(), &backend)
            .map_err(|e| clip(e.to_string()))?;
        let report = plan.dry_run(&backend).map_err(|e| clip(e.to_string()))?;
        if report.effective_changes == 0 {
            return Ok(format!("{} is already in place.", depth.label()));
        }
        let n = report.effective_changes;
        plan.apply(&mut backend).map_err(|e| clip(e.to_string()))?;
        Ok(format!(
            "Applied {n} {} change(s). The journal can undo them.",
            depth.label().to_ascii_lowercase()
        ))
    }
    #[cfg(not(windows))]
    {
        let _ = depth;
        Err("Privacy apply runs on Windows.".into())
    }
}

pub fn preview_minimal() -> Result<ShieldPreview, String> {
    preview(ShieldDepth::Minimal)
}

pub fn apply_minimal() -> Result<String, String> {
    apply(ShieldDepth::Minimal)
}

fn clip(text: String) -> String {
    text.chars().take(400).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nx_privacy::DryRunDiff;

    #[test]
    fn format_lists_only_real_changes() {
        let report = DryRunReport {
            total_steps: 2,
            effective_changes: 1,
            noops: 1,
            diffs: vec![
                DryRunDiff {
                    step_index: 0,
                    description: "AllowTelemetry".into(),
                    would_change: true,
                    current_state: "1".into(),
                    target_state: "0".into(),
                },
                DryRunDiff {
                    step_index: 1,
                    description: "noop step".into(),
                    would_change: false,
                    current_state: "0".into(),
                    target_state: "0".into(),
                },
            ],
        };
        let preview = format_preview(&report);
        assert_eq!(preview.changes, 1);
        assert!(preview.summary.contains("AllowTelemetry"));
        assert!(!preview.summary.contains("noop step"));
        assert!(preview.summary.contains("APPLY"));
    }

    #[test]
    fn advanced_needs_a_second_tap_and_keeps_files() {
        assert!(needs_second_confirm(ShieldDepth::Advanced));
        assert!(!needs_second_confirm(ShieldDepth::Minimal));
        assert!(!needs_second_confirm(ShieldDepth::Chosen));
        let banner = ShieldDepth::Advanced.banner();
        assert!(banner.contains("Widgets"));
        assert!(banner.contains("OneDrive"));
        assert!(banner.contains("Files stay"));
        assert!(!banner.to_ascii_lowercase().contains("camera"));
    }
}

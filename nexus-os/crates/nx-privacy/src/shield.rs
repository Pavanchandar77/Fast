use serde::{Deserialize, Serialize};

use crate::backup::RollbackReceipt;
use crate::error::ShieldError;
use crate::hosts::HostsPlanner;
use crate::killswitch::{KillSwitchConfig, KillSwitchPlanner};
use crate::plan::{DryRunReport, MutationPlan, MutationStep};
use crate::system::{RegistryHive, RegistryValue, SystemBackend};
use crate::telemetry::{TelemetryKillOptions, TelemetryPlanner};
use crate::trackers::{AD_AND_TRACKER_HOSTS, TELEMETRY_HOSTS};
use crate::wfp::{WfpEngine, WfpRule};

/// Depth of a privacy apply. Minimal is safe to run from one button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyDepth {
    Minimal,
    /// Full shield the user opted into one tweak at a time.
    Chosen,
    /// Stricter telemetry only: services, tasks, policies, advertising id,
    /// activity history, Copilot, Recall, and telemetry hosts.
    /// Does not remove apps and does not touch camera or microphone consent.
    Telemetry,
    /// Hide the Widgets taskbar button and stop OneDrive sync.
    /// Files stay. OneDrive is not uninstalled. AppX packages stay.
    /// Camera, microphone, and location consent are not changed.
    Advanced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyShieldConfig {
    pub telemetry: TelemetryKillOptions,
    pub kill_switches: KillSwitchConfig,
    pub block_trackers: bool,
    pub custom_blocked_domains: Vec<String>,
    pub wfp_rules: Vec<WfpRule>,
    pub dynamic_wfp_session: bool,
}

impl Default for PrivacyShieldConfig {
    fn default() -> Self {
        Self {
            telemetry: TelemetryKillOptions::default(),
            kill_switches: KillSwitchConfig::default(),
            block_trackers: true,
            custom_blocked_domains: Vec::new(),
            wfp_rules: Vec::new(),
            dynamic_wfp_session: true,
        }
    }
}

pub struct PrivacyShield {
    config: PrivacyShieldConfig,
    wfp_engine: WfpEngine,
}

/// Two registry writes. No uninstall, no AppX removal, no camera consent.
fn advanced_plan() -> Result<MutationPlan, ShieldError> {
    let mut plan = MutationPlan::new();
    plan.push(MutationStep::SetRegistry {
        hive: RegistryHive::Hkcu,
        subkey: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced".into(),
        value_name: "TaskbarDa".into(),
        target: RegistryValue::Dword(0),
        description: "Hide the Widgets button on the taskbar".into(),
    });
    plan.push(MutationStep::SetRegistry {
        hive: RegistryHive::Hklm,
        subkey: r"SOFTWARE\Policies\Microsoft\Windows\OneDrive".into(),
        value_name: "DisableFileSyncNGSC".into(),
        target: RegistryValue::Dword(1),
        description: "Stop OneDrive sync. Files stay on this PC. OneDrive is not removed.".into(),
    });
    Ok(plan)
}

impl Default for PrivacyShield {
    fn default() -> Self {
        Self::new(PrivacyShieldConfig::default())
    }
}

impl PrivacyShield {
    pub fn new(config: PrivacyShieldConfig) -> Self {
        let wfp_engine = if config.dynamic_wfp_session {
            WfpEngine::new()
        } else {
            WfpEngine::new_persistent()
        };
        Self { config, wfp_engine }
    }

    pub fn config(&self) -> &PrivacyShieldConfig {
        &self.config
    }

    pub fn wfp_engine(&self) -> &WfpEngine {
        &self.wfp_engine
    }

    pub fn wfp_engine_mut(&mut self) -> &mut WfpEngine {
        &mut self.wfp_engine
    }

    /// How deep a privacy apply goes.
    ///
    /// `Minimal` is the only set a single button may run: telemetry service,
    /// the AllowTelemetry policy, and activity history. `Chosen` is the full
    /// shield the user opted into one tweak at a time.
    pub fn plan_depth(
        &self,
        depth: PrivacyDepth,
        backend: &impl SystemBackend,
    ) -> Result<MutationPlan, ShieldError> {
        match depth {
            PrivacyDepth::Minimal => {
                let minimal = TelemetryKillOptions {
                    disable_services: true,
                    disable_scheduled_tasks: false,
                    disable_telemetry_policies: true,
                    disable_advertising_id: false,
                    disable_activity_history: true,
                    disable_copilot: false,
                    disable_recall: false,
                    block_telemetry_hosts: false,
                };
                TelemetryPlanner::build_plan(&minimal, backend)
            }
            PrivacyDepth::Telemetry => {
                TelemetryPlanner::build_plan(&TelemetryKillOptions::default(), backend)
            }
            PrivacyDepth::Chosen => self.plan(backend),
            PrivacyDepth::Advanced => advanced_plan(),
        }
    }

    /// Plans all system mutations across telemetry, device kill-switches,
    /// tracker hosts blocking, and WFP rules.
    pub fn plan(&self, backend: &impl SystemBackend) -> Result<MutationPlan, ShieldError> {
        let mut overall_plan = MutationPlan::new();

        // 1. Telemetry kill plan
        let telemetry_plan = TelemetryPlanner::build_plan(&self.config.telemetry, backend)?;
        overall_plan.extend(telemetry_plan);

        // 2. Kill switch plan (camera, mic, location)
        let killswitch_plan = KillSwitchPlanner::build_plan(&self.config.kill_switches, backend)?;
        overall_plan.extend(killswitch_plan);

        // 3. Trackers & Ad domain blocking
        if self.config.block_trackers {
            let mut all_domains: Vec<String> = TELEMETRY_HOSTS
                .iter()
                .chain(AD_AND_TRACKER_HOSTS.iter())
                .map(|&s| s.to_string())
                .collect();

            for custom in &self.config.custom_blocked_domains {
                all_domains.push(custom.clone());
            }

            if let Some(step) = HostsPlanner::plan_update(backend, &all_domains)? {
                overall_plan.push(step);
            }
        }

        // 4. WFP rules
        for rule in &self.config.wfp_rules {
            overall_plan.push(MutationStep::InstallWfpRule {
                rule: rule.clone(),
                description: format!("WFP: Install rule #{}: '{}'", rule.rule_id, rule.name),
            });
        }

        Ok(overall_plan)
    }

    /// Dry run: logs the plan and diffs, verifies zero mutations are performed.
    pub fn dry_run(&self, backend: &impl SystemBackend) -> Result<DryRunReport, ShieldError> {
        let plan = self.plan(backend)?;
        plan.dry_run(backend)
    }

    /// Applies the planned mutations against the backend.
    /// Invariant: Records a backup entry before modifying any state.
    pub fn apply(&self, backend: &mut impl SystemBackend) -> Result<RollbackReceipt, ShieldError> {
        let plan = self.plan(backend)?;
        plan.apply(backend)
    }

    /// Reverts all changes in a rollback receipt, restoring prior system state.
    pub fn rollback(
        &self,
        receipt: &RollbackReceipt,
        backend: &mut impl SystemBackend,
    ) -> Result<(), ShieldError> {
        receipt.rollback(backend)
    }
}

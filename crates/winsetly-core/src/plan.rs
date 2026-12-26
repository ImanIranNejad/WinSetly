//! The deployment plan: an ordered, inspectable list of steps built
//! from a profile and the operator's choices. Dry Run prints exactly
//! this plan; execution walks it. App and driver failures never abort
//! the deployment, they land in the final report.

use crate::apps;
use crate::diskpart;
use crate::error::Result;
use crate::partition::{DiskLayout, PlannedPartition};
use crate::profile::{PartitionMode, Profile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Validate,
    Partition,
    ApplyImage,
    InjectDrivers,
    WriteUnattend,
    InstallApps,
    Report,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub kind: StepKind,
    pub title: String,
    /// Exact commands or actions, shown verbatim in Dry Run.
    pub detail: String,
    /// When false, a failure is recorded and the deployment continues.
    pub fatal_on_error: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeploymentPlan {
    pub steps: Vec<Step>,
    pub dry_run: bool,
}

impl DeploymentPlan {
    pub fn render(&self) -> String {
        let mut out = String::new();
        if self.dry_run {
            out.push_str("DRY RUN: nothing will be written to disk.\n\n");
        }
        for (i, step) in self.steps.iter().enumerate() {
            out.push_str(&format!("{}. {}\n", i + 1, step.title));
            for line in step.detail.lines() {
                out.push_str(&format!("   {line}\n"));
            }
        }
        out
    }
}

/// Everything needed to build a plan. Image/driver/app sources are
/// paths or URLs resolved by the agent (server share or offline USB).
pub struct PlanInput<'a> {
    pub profile: &'a Profile,
    pub disk_number: u32,
    pub disk_size_mib: u64,
    pub layout: DiskLayout,
    pub partitions: &'a [PlannedPartition],
    pub image_path: &'a str,
    pub image_index: u32,
    pub driver_source: Option<&'a str>,
    pub dry_run: bool,
}

pub fn build(input: &PlanInput) -> Result<DeploymentPlan> {
    input.profile.validate()?;
    let partition_script = match input.profile.partition_mode {
        PartitionMode::Auto => diskpart::auto_layout_script(
            input.disk_number,
            input.layout,
            input.disk_size_mib,
            input.partitions,
        )?,
        PartitionMode::ManualExisting => diskpart::manual_target_script(
            input.disk_number,
            input.layout,
            input.disk_size_mib,
            input.partitions,
        )?,
    };

    let mut steps = vec![
        Step {
            kind: StepKind::Validate,
            title: "Validate target disk and image".into(),
            detail: format!(
                "disk {} ({} MiB), image {} index {}",
                input.disk_number, input.disk_size_mib, input.image_path, input.image_index
            ),
            fatal_on_error: true,
        },
        Step {
            kind: StepKind::Partition,
            title: match input.profile.partition_mode {
                PartitionMode::Auto => "Partition disk (standard layout)".into(),
                PartitionMode::ManualExisting => {
                    "Format chosen partition, preserve the rest".into()
                }
            },
            detail: partition_script.trim_end().to_string(),
            fatal_on_error: true,
        },
        Step {
            kind: StepKind::ApplyImage,
            title: format!(
                "Apply {} {}",
                input.profile.windows.version.label(),
                input.profile.windows.edition
            ),
            detail: format!(
                "dism /Apply-Image /ImageFile:{} /Index:{} /ApplyDir:W:\\",
                input.image_path, input.image_index
            ),
            fatal_on_error: true,
        },
    ];

    if let Some(source) = input.driver_source {
        steps.push(Step {
            kind: StepKind::InjectDrivers,
            title: "Inject drivers (offline)".into(),
            detail: format!("dism /Image:W:\\ /Add-Driver /Driver:{source} /Recurse"),
            fatal_on_error: false,
        });
    }

    steps.push(Step {
        kind: StepKind::WriteUnattend,
        title: "Write unattend.xml and boot files".into(),
        detail: "W:\\Windows\\Panther\\unattend.xml + bcdboot W:\\Windows /s S:".into(),
        fatal_on_error: true,
    });

    let app_names: Vec<String> = input
        .profile
        .apps
        .iter()
        .map(|id| {
            apps::find(id)
                .map(|a| a.name.to_string())
                .unwrap_or_else(|| id.clone())
        })
        .collect();
    if !app_names.is_empty() {
        steps.push(Step {
            kind: StepKind::InstallApps,
            title: format!("Install {} apps after first logon", app_names.len()),
            detail: app_names.join(", "),
            fatal_on_error: false,
        });
    }

    steps.push(Step {
        kind: StepKind::Report,
        title: "Send report and logs to server".into(),
        detail: "Installed/failed apps and drivers are listed in the final report.".into(),
        fatal_on_error: false,
    });

    Ok(DeploymentPlan {
        steps,
        dry_run: input.dry_run,
    })
}

/// Outcome of one non-fatal item (app or driver), for the final report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemResult {
    pub name: String,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FinalReport {
    pub items: Vec<ItemResult>,
}

impl FinalReport {
    pub fn failures(&self) -> Vec<&ItemResult> {
        self.items.iter().filter(|i| !i.ok).collect()
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for item in &self.items {
            out.push_str(&format!(
                "[{}] {} {}\n",
                if item.ok { "ok" } else { "FAILED" },
                item.name,
                item.message
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partition::default_plan;

    fn input<'a>(profile: &'a Profile, partitions: &'a [PlannedPartition]) -> PlanInput<'a> {
        PlanInput {
            profile,
            disk_number: 0,
            disk_size_mib: 500 * 1024,
            layout: DiskLayout::Gpt,
            partitions,
            image_path: "\\\\server\\images\\win11.wim",
            image_index: 1,
            driver_source: Some("\\\\server\\drivers\\model-x"),
            dry_run: true,
        }
    }

    #[test]
    fn plan_is_ordered_and_dry_run_renders_commands() {
        let profile = Profile::new_default("office", "Office");
        let partitions = default_plan(DiskLayout::Gpt, 500 * 1024).unwrap();
        let plan = build(&input(&profile, &partitions)).unwrap();
        let kinds: Vec<StepKind> = plan.steps.iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            vec![
                StepKind::Validate,
                StepKind::Partition,
                StepKind::ApplyImage,
                StepKind::InjectDrivers,
                StepKind::WriteUnattend,
                StepKind::InstallApps,
                StepKind::Report,
            ]
        );
        let text = plan.render();
        assert!(text.starts_with("DRY RUN"));
        assert!(text.contains("clean"));
        assert!(text.contains("/Apply-Image"));
    }

    #[test]
    fn apps_and_drivers_are_non_fatal() {
        let profile = Profile::new_default("office", "Office");
        let partitions = default_plan(DiskLayout::Gpt, 500 * 1024).unwrap();
        let plan = build(&input(&profile, &partitions)).unwrap();
        for step in &plan.steps {
            match step.kind {
                StepKind::InstallApps | StepKind::InjectDrivers => {
                    assert!(!step.fatal_on_error)
                }
                StepKind::Partition | StepKind::ApplyImage => assert!(step.fatal_on_error),
                _ => {}
            }
        }
    }

    #[test]
    fn report_lists_failures() {
        let report = FinalReport {
            items: vec![
                ItemResult {
                    name: "Chrome".into(),
                    ok: true,
                    message: String::new(),
                },
                ItemResult {
                    name: "WinRAR".into(),
                    ok: false,
                    message: "exit code 1".into(),
                },
            ],
        };
        assert_eq!(report.failures().len(), 1);
        assert!(report.render().contains("[FAILED] WinRAR"));
    }
}

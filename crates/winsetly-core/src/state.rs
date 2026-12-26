//! Deployment state machine. One machine moves through these states; the
//! agent reports each transition to the server, which shows live progress.
//! App/driver failures do not fail the deployment: they are collected and
//! reported at the end, so `InstallingApps` still leads to `Finalizing`.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentState {
    #[default]
    Idle,
    Validating,
    Partitioning,
    ApplyingImage,
    InjectingDrivers,
    Configuring,
    InstallingApps,
    Finalizing,
    Completed,
    Failed,
    Cancelled,
}

impl DeploymentState {
    pub fn label(&self) -> &'static str {
        match self {
            DeploymentState::Idle => "Idle",
            DeploymentState::Validating => "Validating",
            DeploymentState::Partitioning => "Partitioning",
            DeploymentState::ApplyingImage => "Applying image",
            DeploymentState::InjectingDrivers => "Injecting drivers",
            DeploymentState::Configuring => "Configuring",
            DeploymentState::InstallingApps => "Installing apps",
            DeploymentState::Finalizing => "Finalizing",
            DeploymentState::Completed => "Completed",
            DeploymentState::Failed => "Failed",
            DeploymentState::Cancelled => "Cancelled",
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            DeploymentState::Completed | DeploymentState::Failed | DeploymentState::Cancelled
        )
    }

    /// Rough overall progress for the dashboard bar. The agent may refine
    /// within a stage; stages never move the bar backwards.
    pub fn base_percent(&self) -> u8 {
        match self {
            DeploymentState::Idle => 0,
            DeploymentState::Validating => 2,
            DeploymentState::Partitioning => 5,
            DeploymentState::ApplyingImage => 15,
            DeploymentState::InjectingDrivers => 65,
            DeploymentState::Configuring => 75,
            DeploymentState::InstallingApps => 82,
            DeploymentState::Finalizing => 96,
            DeploymentState::Completed => 100,
            DeploymentState::Failed | DeploymentState::Cancelled => 0,
        }
    }

    pub fn can_transition_to(&self, next: DeploymentState) -> bool {
        use DeploymentState::*;
        if self.is_terminal() {
            return false;
        }
        if matches!(next, Failed | Cancelled) {
            return true;
        }
        matches!(
            (self, next),
            (Idle, Validating)
                | (Validating, Partitioning)
                | (Partitioning, ApplyingImage)
                | (ApplyingImage, InjectingDrivers)
                | (InjectingDrivers, Configuring)
                | (Configuring, InstallingApps)
                | (InstallingApps, Finalizing)
                | (Finalizing, Completed)
        )
    }

    pub fn transition(&mut self, next: DeploymentState) -> Result<()> {
        if self.can_transition_to(next) {
            *self = next;
            Ok(())
        } else {
            Err(Error::InvalidTransition {
                from: self.label().to_string(),
                to: next.label().to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DeploymentState::*;
    use super::*;

    #[test]
    fn happy_path_walks_all_stages() {
        let mut state = DeploymentState::default();
        for next in [
            Validating,
            Partitioning,
            ApplyingImage,
            InjectingDrivers,
            Configuring,
            InstallingApps,
            Finalizing,
            Completed,
        ] {
            state.transition(next).unwrap();
        }
        assert!(state.is_terminal());
        assert_eq!(state.base_percent(), 100);
    }

    #[test]
    fn skipping_stages_is_rejected() {
        let mut state = Idle;
        assert!(state.transition(ApplyingImage).is_err());
        assert_eq!(state, Idle);
    }

    #[test]
    fn failure_and_cancel_allowed_until_terminal() {
        let mut state = ApplyingImage;
        state.transition(Failed).unwrap();
        assert!(state.transition(Validating).is_err());
        let mut state = Validating;
        state.transition(Cancelled).unwrap();
        assert!(state.is_terminal());
    }

    #[test]
    fn percent_never_decreases_along_happy_path() {
        let stages = [
            Idle,
            Validating,
            Partitioning,
            ApplyingImage,
            InjectingDrivers,
            Configuring,
            InstallingApps,
            Finalizing,
            Completed,
        ];
        for pair in stages.windows(2) {
            assert!(pair[1].base_percent() >= pair[0].base_percent());
        }
    }
}

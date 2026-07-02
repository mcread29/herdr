use std::path::{Path, PathBuf};

use super::{git_branch, WorktreeSpaceMembership};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RepoWorkspaceIdentity {
    pub id: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeEnvironmentIdentity {
    pub id: String,
    pub path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RuntimeWorkspaceIdentity {
    pub repo: RepoWorkspaceIdentity,
    pub worktree: WorktreeEnvironmentIdentity,
}

pub(crate) fn repo_workspace_identity(path: impl AsRef<Path>) -> RepoWorkspaceIdentity {
    let path = crate::worktree::canonical_or_original(path.as_ref());
    RepoWorkspaceIdentity {
        id: path.display().to_string(),
        path,
    }
}

pub(crate) fn worktree_environment_identity(
    path: impl AsRef<Path>,
    branch: Option<String>,
    head: Option<String>,
) -> WorktreeEnvironmentIdentity {
    let path = crate::worktree::canonical_or_original(path.as_ref());
    let suffix = branch
        .as_deref()
        .map(|branch| format!("branch:{branch}"))
        .or_else(|| head.as_deref().map(|head| format!("head:{head}")))
        .unwrap_or_else(|| "path".to_string());
    WorktreeEnvironmentIdentity {
        id: format!("{}#{suffix}", path.display()),
        path,
        branch,
        head,
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn git_head(cwd: &Path) -> Option<String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let head = String::from_utf8(output.stdout).ok()?;
    let head = head.trim();
    (!head.is_empty()).then(|| head.to_string())
}

pub(crate) fn runtime_identity_for_membership(
    membership: &WorktreeSpaceMembership,
) -> RuntimeWorkspaceIdentity {
    runtime_workspace_identity(
        &membership.repo_root,
        &membership.checkout_path,
        git_branch(&membership.checkout_path),
        git_head(&membership.checkout_path),
    )
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn runtime_workspace_identity(
    repo_path: impl AsRef<Path>,
    worktree_path: impl AsRef<Path>,
    branch: Option<String>,
    head: Option<String>,
) -> RuntimeWorkspaceIdentity {
    RuntimeWorkspaceIdentity {
        repo: repo_workspace_identity(repo_path),
        worktree: worktree_environment_identity(worktree_path, branch, head),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worktree_identity_uses_full_path_to_avoid_nested_collisions() {
        let one = worktree_environment_identity(
            "/repos/herdr/dev",
            Some("feature".to_string()),
            Some("abc".to_string()),
        );
        let nested = worktree_environment_identity(
            "/repos/herdr/init0/dev",
            Some("feature".to_string()),
            Some("abc".to_string()),
        );

        assert_ne!(one.id, nested.id);
        assert!(nested.id.contains("/init0/dev#branch:feature"));
    }

    #[test]
    fn runtime_identity_keeps_legacy_state_optional() {
        let mut state = crate::app::AppState::test_with_adversarial_identity_state();
        state.workspaces[0].runtime_identity = None;

        state.assert_invariants_for_test();
    }

    #[test]
    fn runtime_identity_includes_repo_and_detached_head() {
        let identity = runtime_workspace_identity(
            "/repos/herdr",
            "/repos/herdr/detached",
            None,
            Some("abcdef".to_string()),
        );

        assert_eq!(identity.repo.id, "/repos/herdr");
        assert!(identity.worktree.id.ends_with("#head:abcdef"));
    }
}

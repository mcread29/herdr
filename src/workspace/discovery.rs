use std::path::Path;

#[derive(
    Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct WorkspaceDiscoverySummary {
    pub repos_root: String,
    pub repos_root_exists: bool,
    pub diagnostics: Vec<String>,
    pub repositories: Vec<RepoWorkspace>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct RepoWorkspace {
    pub id: String,
    pub name: String,
    pub path: String,
    pub bare_git_dir: String,
    pub worktrees: Vec<WorktreeEnvironment>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct WorktreeEnvironment {
    pub id: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relative_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    pub detached: bool,
    pub bare: bool,
    pub locked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_reason: Option<String>,
    pub prunable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prune_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<WorktreeRuntimeSummary>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub struct WorktreeRuntimeSummary {
    pub workspace_id: String,
    pub pane_count: usize,
    pub tab_count: usize,
    pub agent_status: WorktreeRuntimeAgentStatus,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeRuntimeAgentStatus {
    Idle,
    Working,
    Blocked,
    Done,
    Unknown,
}

pub fn discover_repo_workspaces(repos_root: &Path) -> WorkspaceDiscoverySummary {
    let repos_root = crate::worktree::canonical_or_original(repos_root);
    let repos_root_display = repos_root.display().to_string();
    let mut summary = WorkspaceDiscoverySummary {
        repos_root: repos_root_display.clone(),
        repos_root_exists: repos_root.is_dir(),
        diagnostics: Vec::new(),
        repositories: Vec::new(),
    };

    if !repos_root.exists() {
        summary
            .diagnostics
            .push(format!("repos root does not exist: {repos_root_display}"));
        return summary;
    }
    if !repos_root.is_dir() {
        summary.diagnostics.push(format!(
            "repos root is not a directory: {repos_root_display}"
        ));
        return summary;
    }

    let entries = match std::fs::read_dir(&repos_root) {
        Ok(entries) => entries,
        Err(err) => {
            summary.diagnostics.push(format!(
                "failed to read repos root {}: {err}",
                repos_root.display()
            ));
            return summary;
        }
    };

    let mut candidates = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        left.file_name()
            .cmp(&right.file_name())
            .then(left.cmp(right))
    });

    for candidate in candidates {
        let Some(repo) = discover_repo_candidate(&repos_root, &candidate, &mut summary.diagnostics)
        else {
            continue;
        };
        summary.repositories.push(repo);
    }

    summary
}

fn discover_repo_candidate(
    repos_root: &Path,
    candidate: &Path,
    diagnostics: &mut Vec<String>,
) -> Option<RepoWorkspace> {
    let bare_git_dir = candidate.join(".git");
    if !bare_git_dir_is_bare_repo(&bare_git_dir) {
        return None;
    }

    let entries = match crate::worktree::list_existing_worktrees(&bare_git_dir) {
        Ok(entries) => entries,
        Err(err) => {
            diagnostics.push(format!(
                "failed to list worktrees for {}: {err}",
                candidate.display()
            ));
            return None;
        }
    };
    if entries.is_empty() {
        return None;
    }

    let canonical_candidate = crate::worktree::canonical_or_original(candidate);
    let canonical_bare_git_dir = crate::worktree::canonical_or_original(&bare_git_dir);
    let mut worktrees = entries
        .into_iter()
        .map(|entry| worktree_environment(repos_root, &canonical_candidate, entry))
        .collect::<Vec<_>>();
    worktrees.sort_by(|left, right| {
        left.relative_path
            .cmp(&right.relative_path)
            .then(left.path.cmp(&right.path))
    });

    let repo_identity = super::identity::repo_workspace_identity(&canonical_candidate);
    Some(RepoWorkspace {
        id: repo_identity.id,
        name: candidate
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("repo")
            .to_string(),
        path: canonical_candidate.display().to_string(),
        bare_git_dir: canonical_bare_git_dir.display().to_string(),
        worktrees,
    })
}

fn worktree_environment(
    repos_root: &Path,
    repo_path: &Path,
    entry: crate::worktree::ExistingWorktree,
) -> WorktreeEnvironment {
    let canonical_path = crate::worktree::canonical_or_original(&entry.path);
    let relative_path = canonical_path
        .strip_prefix(repo_path)
        .ok()
        .or_else(|| canonical_path.strip_prefix(repos_root).ok())
        .map(|path| path.display().to_string())
        .filter(|path| !path.is_empty());
    let identity = super::identity::worktree_environment_identity(
        &canonical_path,
        entry.branch.clone(),
        entry.head.clone(),
    );

    WorktreeEnvironment {
        id: identity.id,
        path: canonical_path.display().to_string(),
        relative_path,
        branch: entry.branch,
        head: entry.head,
        detached: entry.is_detached,
        bare: entry.is_bare,
        locked: entry.is_locked,
        lock_reason: entry.lock_reason,
        prunable: entry.is_prunable,
        prune_reason: entry.prune_reason,
        runtime: None,
    }
}

fn bare_git_dir_is_bare_repo(path: &Path) -> bool {
    path.join("HEAD").is_file()
        && path.join("objects").is_dir()
        && path.join("refs").is_dir()
        && read_git_config_value(&path.join("config"), "core", "bare")
            .is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn read_git_config_value(path: &Path, section: &str, key: &str) -> Option<String> {
    let contents = std::fs::read_to_string(path).ok()?;
    let mut in_section = false;
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(section_name) = line
            .strip_prefix('[')
            .and_then(|line| line.split_once(']').map(|(name, _)| name))
        {
            in_section = section_name.trim().eq_ignore_ascii_case(section);
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(key) {
            return Some(value.trim().to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn unique_temp_path(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("herdr-{name}-{}-{nanos}", std::process::id()))
    }

    fn run_git(repo: &Path, args: &[&str]) {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git -C {} {} failed: {}",
            repo.display(),
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn create_repo_workspace(root: &Path, name: &str) -> PathBuf {
        let repo = root.join(name);
        std::fs::create_dir_all(&repo).unwrap();
        run_git(&repo, &["init", "--bare", "--quiet", ".git"]);
        run_git(
            &repo.join(".git"),
            &["config", "user.email", "herdr@example.invalid"],
        );
        run_git(&repo.join(".git"), &["config", "user.name", "Herdr Test"]);
        let main = repo.join("main");
        run_git(
            &repo.join(".git"),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "main",
                main.to_str().unwrap(),
            ],
        );
        std::fs::write(main.join("README.md"), "test\n").unwrap();
        run_git(&main, &["add", "README.md"]);
        run_git(&main, &["commit", "--quiet", "-m", "initial"]);
        repo
    }

    #[test]
    fn missing_repos_root_is_non_fatal() {
        let root = unique_temp_path("missing-repos-root");
        let summary = discover_repo_workspaces(&root);
        assert!(!summary.repos_root_exists);
        assert!(summary.repositories.is_empty());
        assert!(summary.diagnostics[0].contains("does not exist"));
    }

    #[test]
    fn discovers_bare_repo_workspaces_with_registered_worktrees() {
        let root = unique_temp_path("repo-discovery");
        std::fs::create_dir_all(&root).unwrap();
        let repo = create_repo_workspace(&root, "alpha");
        let nested = repo.join("init0").join("dev");
        run_git(
            &repo.join(".git"),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "dev",
                nested.to_str().unwrap(),
                "main",
            ],
        );
        std::fs::create_dir_all(root.join("plain-dir")).unwrap();
        let normal = root.join("normal-checkout");
        std::fs::create_dir_all(&normal).unwrap();
        run_git(&normal, &["init", "--quiet"]);

        let summary = discover_repo_workspaces(&root);
        assert!(summary.diagnostics.is_empty());
        assert_eq!(summary.repositories.len(), 1);
        assert_eq!(summary.repositories[0].name, "alpha");
        let relative_paths = summary.repositories[0]
            .worktrees
            .iter()
            .map(|worktree| worktree.relative_path.as_deref())
            .collect::<Vec<_>>();
        assert!(relative_paths.contains(&Some("main")));
        assert!(relative_paths.contains(&Some("init0/dev")));
    }
}

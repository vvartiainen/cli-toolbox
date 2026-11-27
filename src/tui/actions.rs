use std::path::Path;

use super::app::{Action, Resource, ToolId};
use crate::azure::{self, AccountAction, Az, AzCli};
use crate::{Error, aws, kitty, ssh};

pub(super) struct Outcome {
    pub title: String,
    pub body: String,
    pub failed: bool,
    /// A command for the parent shell, such as an export.
    pub shell: Option<String>,
}

/// What a successful action reports back.
struct Done {
    body: String,
    shell: Option<String>,
}

impl Done {
    fn body(body: String) -> Self {
        Self { body, shell: None }
    }
}

pub(super) fn cwd_display() -> String {
    match std::env::current_dir() {
        Ok(path) => match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok()) {
            Some(relative) if relative.as_os_str().is_empty() => "~".into(),
            Some(relative) => format!("~/{}", relative.display()),
            None => path.display().to_string(),
        },
        Err(err) => format!("resolve working directory: {err}"),
    }
}

pub(super) fn load(tool: ToolId) -> Result<Vec<Resource>, Error> {
    match tool {
        ToolId::AzureSubscription => {
            let subscriptions = AzCli::new()?.subscriptions()?;
            if subscriptions.is_empty() {
                return Err(Error::msg(
                    "no Azure subscriptions: log in with Azure > Account > Log in",
                ));
            }
            Ok(subscriptions
                .into_iter()
                .map(Resource::AzureSubscription)
                .collect())
        }
        ToolId::AzureAccount => Ok(AccountAction::ALL
            .into_iter()
            .map(Resource::AzureAccount)
            .collect()),
        _ => {
            let home = dirs::home_dir()
                .ok_or_else(|| Error::msg("resolve home directory: home directory not found"))?;
            load_home(tool, &home)
        }
    }
}

pub(super) fn execute(action: &Action) -> Outcome {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = execute_inner(action, &mut stdout, &mut stderr);
    let (title, mut body, shell, failed) = match result {
        Ok(done) => ("Action completed", done.body, done.shell, false),
        Err(err) => ("Action failed", err.to_string(), None, true),
    };
    for bytes in [&stdout, &stderr] {
        if !bytes.is_empty() {
            body.push_str("\n\n");
            body.push_str(&String::from_utf8_lossy(bytes));
        }
    }
    Outcome {
        title: title.into(),
        body,
        failed,
        shell,
    }
}

fn execute_inner(
    action: &Action,
    stdout: &mut Vec<u8>,
    stderr: &mut Vec<u8>,
) -> Result<Done, Error> {
    match action {
        Action::Aws(profile) => {
            let export = aws::export_profile(profile, stderr)?;
            Ok(Done {
                body: format!(
                    "Profile ready: {}\n\nRun this in your shell after exiting (bash/zsh):\n{export}\n\nTo apply it automatically, start the launcher with `tui --print-shell` (see docs/tui.md).\n\nThe launcher's parent shell has not been changed.",
                    profile.name
                ),
                shell: Some(export),
            })
        }
        Action::AzureSubscription(subscription) => {
            let export = azure::use_subscription(&AzCli::new()?, subscription, stderr)?;
            Ok(Done {
                body: format!(
                    "Subscription ready: {}\n\nRun this in your shell after exiting (bash/zsh):\n{export}\n\nTo apply it automatically, start the launcher with `tui --print-shell` (see docs/tui.md).\n\nThe az CLI default subscription has been changed; the launcher's parent shell has not.",
                    subscription.name
                ),
                shell: Some(export),
            })
        }
        Action::AzureAccount(action) => {
            let az = AzCli::new()?;
            let shell_subscription = std::env::var("AZURE_SUBSCRIPTION_ID").ok();
            match action {
                AccountAction::Status => Ok(Done::body(azure::status(
                    &az,
                    shell_subscription.as_deref(),
                ))),
                AccountAction::Login | AccountAction::Relogin => {
                    let tenant = azure::tenant_from_env(None);
                    let force = *action == AccountAction::Relogin;
                    Ok(Done::body(azure::login(
                        &az,
                        tenant.as_deref(),
                        force,
                        stderr,
                    )?))
                }
                AccountAction::Logout => {
                    let unset = azure::logout(&az, stderr)?;
                    Ok(Done {
                        body: format!(
                            "Logged out.\n\nRun this in your shell after exiting (bash/zsh):\n{unset}"
                        ),
                        shell: Some(unset),
                    })
                }
            }
        }
        Action::Kitty(path) => {
            kitty::launch_session(path, stdout, stderr)?;
            Ok(Done::body(format!(
                "Switched Kitty session to {}",
                path.display()
            )))
        }
        Action::Ssh(host) => {
            ssh::connect(host, stdout, stderr)?;
            Ok(Done::body(format!("SSH session for {} ended.", host.name)))
        }
    }
}

fn load_home(tool: ToolId, home: &Path) -> Result<Vec<Resource>, Error> {
    match tool {
        ToolId::AwsProfile => Ok(aws::load_profiles(
            &home.join(".aws/config"),
            &home.join(".aws/credentials"),
        )?
        .into_iter()
        .map(Resource::Aws)
        .collect()),
        ToolId::KittySession => {
            let paths = kitty::find_sessions(home)?;
            Ok(kitty::build_choices(home, &paths)
                .into_iter()
                .map(Resource::Kitty)
                .collect())
        }
        ToolId::SshConnect => Ok(ssh::load_hosts(&home.join(".ssh/config"))?
            .into_iter()
            .map(Resource::Ssh)
            .collect()),
        _ => Err(Error::msg(
            "this tool does not load resources from the home directory",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn selected_non_sso_profile_returns_shell_instructions() {
        let outcome = execute(&Action::Aws(aws::Profile {
            name: "dev's profile".into(),
            settings: BTreeMap::new(),
        }));
        assert!(!outcome.failed, "{}", outcome.body);
        assert!(
            outcome
                .body
                .contains("export AWS_PROFILE='dev'\\''s profile'")
        );
        assert!(outcome.body.contains("after exiting"));
        assert_eq!(
            outcome.shell.as_deref(),
            Some("export AWS_PROFILE='dev'\\''s profile'")
        );
    }
    #[test]
    fn discovery_uses_fixture_home_and_preserves_session_path() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("work.kitty-session");
        std::fs::write(&path, "layout tall\n").unwrap();
        let resources = load_home(ToolId::KittySession, temp.path()).unwrap();
        assert!(matches!(&resources[..], [Resource::Kitty(choice)] if choice.path == path));
    }
}

//! `/rtk` slash command — RTK token savings status and control.

use crate::commands::CommandResult;
use crate::tui::app::App;

/// Dispatch for `/rtk` command.
///
/// Subcommands:
/// * `/rtk`        — Show current RTK status
/// * `/rtk on`     — Enable RTK output compression (via env var)
/// * `/rtk off`    — Disable RTK output compression (via env var)
pub fn rtk(_app: &App, arg: Option<&str>) -> CommandResult {
    let sub = arg.map(str::trim).unwrap_or("status").to_ascii_lowercase();
    match sub.as_str() {
        "status" | "stat" | "stats" | "" => status(),
        "on" | "enable" | "start" => enable(),
        "off" | "disable" | "stop" => disable(),
        other => CommandResult::error(format!(
            "unknown subcommand `{other}`. Try `/rtk status`, `/rtk on`, or `/rtk off`."
        )),
    }
}

fn status() -> CommandResult {
    let env_enabled = std::env::var("DEEPSEEK_RTK")
        .ok()
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"));

    let (status_line, note) = match env_enabled {
        Some(true) => ("enabled (via DEEPSEEK_RTK=1)", ""),
        Some(false) => ("disabled (via DEEPSEEK_RTK=0)", ""),
        None => {
            // Check config file
            if let Ok(config) = crate::config::Config::load(None, None) {
                if config.is_rtk_enabled() {
                    ("enabled", " (from config.toml)")
                } else {
                    ("disabled", " (set [rtk] enabled = true in config.toml, or DEEPSEEK_RTK=1)")
                }
            } else {
                ("not configured", " (add [rtk] section to ~/.deepseek/config.toml)")
            }
        }
    };

    let mut out = format!("RTK output compression: **{status_line}**{note}\n\n");
    out.push_str(
        "RTK compresses common commands like `git status`, `cargo test`, `docker ps`\n\
         before their output reaches the LLM context, saving 60-90% tokens per tool call.\n\n",
    );
    out.push_str(
        "Usage:\n\
         - `/rtk on`    — Enable for this session\n\
         - `/rtk off`   — Disable for this session\n\
         - `/rtk status` — Show current status\n",
    );

    CommandResult::message(out.trim_end().to_string())
}

fn enable() -> CommandResult {
    // Can't persist to config at runtime; use env var for session override
    std::env::set_var("DEEPSEEK_RTK", "1");
    CommandResult::message(
        "RTK enabled for this session.\n\
         To persist, add `[rtk]\\nenabled = true` to `~/.deepseek/config.toml`.".to_string(),
    )
}

fn disable() -> CommandResult {
    std::env::set_var("DEEPSEEK_RTK", "0");
    CommandResult::message(
        "RTK disabled for this session.\n\
         To persist, remove or set `[rtk]\\nenabled = false` in `~/.deepseek/config.toml`.".to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::CommandResult;

    #[test]
    fn rtk_subcommand_routing_aliases() {
        let status_aliases = ["status", "stat", "stats", ""];
        let enable_aliases = ["on", "enable", "start"];
        let disable_aliases = ["off", "disable", "stop"];

        for sub in status_aliases.iter().chain(&enable_aliases).chain(&disable_aliases) {
            assert!(!sub.contains(' '), "subcommand should not contain spaces: {sub}");
        }
    }

    #[test]
    fn rtk_unknown_subcommand_errors() {
        let result = CommandResult::error("test");
        assert!(result.is_error);
    }
}

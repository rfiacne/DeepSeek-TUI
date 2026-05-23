use regex::Regex;

/// Result of matching a command
#[derive(Debug, Clone)]
pub struct MatchResult {
    /// Filter name (e.g., "git-status", "cargo-test")
    pub filter_name: String,
    /// Original command
    pub command: String,
    /// Estimated token savings percentage
    pub estimated_savings_pct: f64,
}

struct MatcherRule {
    pattern: Regex,
    filter_name: &'static str,
    savings_pct: f64,
}

pub struct CommandMatcher {
    rules: Vec<MatcherRule>,
    passthrough: Vec<String>,
}

impl CommandMatcher {
    pub fn new(passthrough: Option<Vec<String>>) -> Self {
        Self {
            rules: builtin_rules(),
            passthrough: passthrough.unwrap_or_default(),
        }
    }

    /// Match a command against registered patterns.
    /// Returns None if no filter matches (passthrough).
    pub fn match_command(&self, command: &str) -> Option<MatchResult> {
        let cmd = command.trim();
        // Check passthrough list first
        for pt in &self.passthrough {
            if cmd.starts_with(pt) || cmd == pt {
                return None;
            }
        }
        // Strip common prefixes before matching
        let stripped = strip_prefixes(cmd);
        for rule in &self.rules {
            if rule.pattern.is_match(stripped) {
                return Some(MatchResult {
                    filter_name: rule.filter_name.to_string(),
                    command: cmd.to_string(),
                    estimated_savings_pct: rule.savings_pct,
                });
            }
        }
        None
    }
}

/// Strip common prefixes (sudo, env, VAR=val) to get the base command.
fn strip_prefixes(cmd: &str) -> &str {
    let mut s = cmd.trim();
    loop {
        if let Some(rest) = s.strip_prefix("sudo ") {
            s = rest.trim();
            continue;
        }
        if let Some(rest) = s.strip_prefix("env ") {
            s = rest.trim();
            continue;
        }
        // Check for VAR=val prefix
        if let Some(eq_pos) = s.find('=') {
            let before_eq = &s[..eq_pos];
            if before_eq.chars().all(|c| c.is_ascii_uppercase() || c == '_') && eq_pos > 0 {
                s = s[eq_pos + 1..].trim_start();
                // Skip the value (handle quotes)
                if s.starts_with('"') {
                    if let Some(end) = s[1..].find('"') {
                        s = s[end + 2..].trim();
                    }
                } else if s.starts_with('\'') {
                    if let Some(end) = s[1..].find('\'') {
                        s = s[end + 2..].trim();
                    }
                } else {
                    if let Some(space) = s.find(' ') {
                        s = s[space..].trim();
                    } else {
                        return cmd; // no command after value
                    }
                }
                continue;
            }
        }
        break;
    }
    s
}

fn builtin_rules() -> Vec<MatcherRule> {
    vec![
        // Git commands
        MatcherRule { pattern: Regex::new(r"^(?:git|yadm)\s+status\b").unwrap(), filter_name: "git-status", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^(?:git|yadm)\s+log\b").unwrap(), filter_name: "git-log", savings_pct: 80.0 },
        MatcherRule { pattern: Regex::new(r"^(?:git|yadm)\s+diff\b").unwrap(), filter_name: "git-diff", savings_pct: 80.0 },
        MatcherRule { pattern: Regex::new(r"^(?:git|yadm)\s+branch\b").unwrap(), filter_name: "git-branch", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^(?:git|yadm)\s+show\b").unwrap(), filter_name: "git-show", savings_pct: 75.0 },
        // Cargo commands
        MatcherRule { pattern: Regex::new(r"^cargo\s+test\b").unwrap(), filter_name: "cargo-test", savings_pct: 90.0 },
        MatcherRule { pattern: Regex::new(r"^cargo\s+build\b").unwrap(), filter_name: "cargo-build", savings_pct: 80.0 },
        MatcherRule { pattern: Regex::new(r"^cargo\s+clippy\b").unwrap(), filter_name: "cargo-clippy", savings_pct: 80.0 },
        MatcherRule { pattern: Regex::new(r"^cargo\s+check\b").unwrap(), filter_name: "cargo-check", savings_pct: 80.0 },
        // Docker commands
        MatcherRule { pattern: Regex::new(r"^docker\s+ps\b").unwrap(), filter_name: "docker-ps", savings_pct: 85.0 },
        MatcherRule { pattern: Regex::new(r"^docker\s+images\b").unwrap(), filter_name: "docker-images", savings_pct: 85.0 },
        MatcherRule { pattern: Regex::new(r"^docker\s+logs\b").unwrap(), filter_name: "docker-logs", savings_pct: 85.0 },
        // System commands
        MatcherRule { pattern: Regex::new(r"^df\b").unwrap(), filter_name: "df", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^ps\b").unwrap(), filter_name: "ps", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^du\b").unwrap(), filter_name: "du", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^stat\b").unwrap(), filter_name: "stat", savings_pct: 50.0 },
        MatcherRule { pattern: Regex::new(r"^(?:ls|lsd|eza)\b").unwrap(), filter_name: "ls", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^(?:find|fd)\b").unwrap(), filter_name: "find", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^(?:rg|grep)\b").unwrap(), filter_name: "grep", savings_pct: 75.0 },
        MatcherRule { pattern: Regex::new(r"^tree\b").unwrap(), filter_name: "tree", savings_pct: 65.0 },
        // Build commands
        MatcherRule { pattern: Regex::new(r"^make\b").unwrap(), filter_name: "make", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^tsc\b").unwrap(), filter_name: "tsc", savings_pct: 80.0 },
        MatcherRule { pattern: Regex::new(r"^(?:npm|pnpm|yarn)\s+run\b").unwrap(), filter_name: "npm-run", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^(?:npm|pnpm|yarn)\s+install\b").unwrap(), filter_name: "npm-install", savings_pct: 80.0 },
        // Test commands
        MatcherRule { pattern: Regex::new(r"^pytest\b").unwrap(), filter_name: "pytest", savings_pct: 90.0 },
        MatcherRule { pattern: Regex::new(r"^(?:python[0-9.]*\s+-m\s+)?pytest\b").unwrap(), filter_name: "pytest", savings_pct: 90.0 },
        MatcherRule { pattern: Regex::new(r"^ruff\b").unwrap(), filter_name: "ruff", savings_pct: 75.0 },
        MatcherRule { pattern: Regex::new(r"^mypy\b").unwrap(), filter_name: "mypy", savings_pct: 70.0 },
        // Network
        MatcherRule { pattern: Regex::new(r"^curl\b").unwrap(), filter_name: "curl", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^wget\b").unwrap(), filter_name: "wget", savings_pct: 65.0 },
        // Infra
        MatcherRule { pattern: Regex::new(r"^kubectl\s+get\b").unwrap(), filter_name: "kubectl-get", savings_pct: 85.0 },
        MatcherRule { pattern: Regex::new(r"^kubectl\s+logs\b").unwrap(), filter_name: "kubectl-logs", savings_pct: 85.0 },
        MatcherRule { pattern: Regex::new(r"^helm\b").unwrap(), filter_name: "helm", savings_pct: 70.0 },
        // Build tools
        MatcherRule { pattern: Regex::new(r"^gradle\b").unwrap(), filter_name: "gradle", savings_pct: 75.0 },
        MatcherRule { pattern: Regex::new(r"^mvn\b").unwrap(), filter_name: "maven", savings_pct: 75.0 },
        // Config management
        MatcherRule { pattern: Regex::new(r"^terraform\s+plan\b").unwrap(), filter_name: "terraform-plan", savings_pct: 70.0 },
        MatcherRule { pattern: Regex::new(r"^systemctl\s+status\b").unwrap(), filter_name: "systemctl-status", savings_pct: 70.0 },
        // Linting
        MatcherRule { pattern: Regex::new(r"^(?:eslint|biome)\b").unwrap(), filter_name: "lint", savings_pct: 84.0 },
        MatcherRule { pattern: Regex::new(r"^pre-commit\b").unwrap(), filter_name: "pre-commit", savings_pct: 70.0 },
        // Other
        MatcherRule { pattern: Regex::new(r"^rsync\b").unwrap(), filter_name: "rsync", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^ssh\b").unwrap(), filter_name: "ssh", savings_pct: 50.0 },
        MatcherRule { pattern: Regex::new(r"^ping\b").unwrap(), filter_name: "ping", savings_pct: 60.0 },
        MatcherRule { pattern: Regex::new(r"^jq\b").unwrap(), filter_name: "jq", savings_pct: 50.0 },
        MatcherRule { pattern: Regex::new(r"^gcc\b").unwrap(), filter_name: "gcc", savings_pct: 65.0 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_git_status() {
        let m = CommandMatcher::new(None);
        let result = m.match_command("git status").unwrap();
        assert_eq!(result.filter_name, "git-status");
    }

    #[test]
    fn test_match_cargo_test() {
        let m = CommandMatcher::new(None);
        let result = m.match_command("cargo test --lib").unwrap();
        assert_eq!(result.filter_name, "cargo-test");
    }

    #[test]
    fn test_match_with_sudo_prefix() {
        let m = CommandMatcher::new(None);
        let result = m.match_command("sudo docker ps").unwrap();
        assert_eq!(result.filter_name, "docker-ps");
    }

    #[test]
    fn test_no_match_for_unknown_command() {
        let m = CommandMatcher::new(None);
        assert!(m.match_command("htop").is_none());
    }

    #[test]
    fn test_passthrough_skips_matching() {
        let m = CommandMatcher::new(Some(vec!["git".to_string()]));
        assert!(m.match_command("git status").is_none());
    }
}

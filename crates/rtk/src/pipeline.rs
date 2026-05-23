use regex::{Regex, RegexSet};

/// A single filter definition loaded from TOML or built-in.
#[derive(Debug, Clone)]
pub struct Filter {
    pub name: String,
    pub description: Option<String>,
    pub match_regex: Regex,
    pub strip_ansi: bool,
    pub replacements: Vec<(Regex, String)>,
    pub strip_lines: Option<RegexSet>,
    pub keep_lines: Option<RegexSet>,
    pub truncate_lines_at: Option<usize>,
    pub head_lines: Option<usize>,
    pub tail_lines: Option<usize>,
    pub max_lines: Option<usize>,
    pub on_empty: Option<String>,
}

impl Filter {
    /// Apply this filter to raw output.
    pub fn apply(&self, output: &str) -> String {
        let mut result = output.to_string();

        // Stage 1: strip ANSI codes
        if self.strip_ansi {
            result = strip_ansi(&result);
        }

        // Stage 2: regex replacements
        for (pattern, replacement) in &self.replacements {
            result = pattern.replace_all(&result, replacement).to_string();
        }

        // Stage 3: strip lines matching
        if let Some(set) = &self.strip_lines {
            result = result
                .lines()
                .filter(|line| !set.is_match(line))
                .collect::<Vec<_>>()
                .join("\n");
        }

        // Stage 4: keep only lines matching
        if let Some(set) = &self.keep_lines {
            result = result
                .lines()
                .filter(|line| set.is_match(line))
                .collect::<Vec<_>>()
                .join("\n");
        }

        // Stage 5: truncate each line
        if let Some(max) = self.truncate_lines_at {
            result = result
                .lines()
                .map(|line| {
                    if line.chars().count() > max {
                        line.chars().take(max).collect::<String>()
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
        }

        // Stage 6: head lines
        if let Some(n) = self.head_lines {
            result = result.lines().take(n).collect::<Vec<_>>().join("\n");
        }

        // Stage 7: tail lines (apply after head)
        if let Some(n) = self.tail_lines {
            let lines: Vec<_> = result.lines().collect();
            if lines.len() > n {
                result = lines[lines.len() - n..].join("\n");
            }
        }

        // Stage 8: max_lines cap
        if let Some(max) = self.max_lines {
            result = result.lines().take(max).collect::<Vec<_>>().join("\n");
        }

        // Stage 9: on_empty fallback
        if result.trim().is_empty() {
            if let Some(msg) = &self.on_empty {
                return msg.clone();
            }
        }

        result
    }
}

fn strip_ansi(s: &str) -> String {
    lazy_static::lazy_static! {
        static ref ANSI_RE: Regex = Regex::new(r"\x1b\[[0-9;]*[mK]").unwrap();
    }
    ANSI_RE.replace_all(s, "").to_string()
}

/// Load built-in filters for common commands.
pub fn builtin_filters() -> Vec<Filter> {
    vec![
        // git-status
        Filter {
            name: "git-status".to_string(),
            description: Some("Compact git status output".to_string()),
            match_regex: Regex::new(r"^git\s+status\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^On branch ",
                r"^nothing to commit, working tree clean",
                r"^Your branch is up to date",
                r"^no changes added to commit",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(50),
            on_empty: Some("git: clean".to_string()),
        },
        // git-log
        Filter {
            name: "git-log".to_string(),
            description: Some("Compact git log output".to_string()),
            match_regex: Regex::new(r"^git\s+log\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: Some(30),
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("git log: no commits".to_string()),
        },
        // git-diff
        Filter {
            name: "git-diff".to_string(),
            description: Some("Compact git diff output".to_string()),
            match_regex: Regex::new(r"^git\s+diff\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^diff --git",
                r"^---",
                r"^\+\+\+",
                r"^@@",
                r"^\+",
                r"^-",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(100),
            on_empty: Some("git diff: no changes".to_string()),
        },
        // cargo-test
        Filter {
            name: "cargo-test".to_string(),
            description: Some("Compact cargo test output".to_string()),
            match_regex: Regex::new(r"^cargo\s+test\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^test .* \.\.\. FAILED",
                r"^test .* \.\.\. ok",
                r"^running \d+ test",
                r"^failures:",
                r"^thread '",
                r"^error\[",
                r"^test result:",
                r"^\s+at ",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(50),
            on_empty: Some("cargo test: all passed".to_string()),
        },
        // cargo-build
        Filter {
            name: "cargo-build".to_string(),
            description: Some("Compact cargo build output".to_string()),
            match_regex: Regex::new(r"^cargo\s+build\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^   Compiling ",
                r"^    Finished ",
                r"^     Running ",
                r"^   Downloading ",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("cargo build: ok".to_string()),
        },
        // cargo-clippy
        Filter {
            name: "cargo-clippy".to_string(),
            description: Some("Compact clippy output".to_string()),
            match_regex: Regex::new(r"^cargo\s+clippy\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^    Checking ",
                r"^    Finished ",
                r"^    Blocking ",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("cargo clippy: clean".to_string()),
        },
        // cargo-check
        Filter {
            name: "cargo-check".to_string(),
            description: Some("Compact cargo check output".to_string()),
            match_regex: Regex::new(r"^cargo\s+check\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^    Checking ",
                r"^    Finished ",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("cargo check: ok".to_string()),
        },
        // docker-ps
        Filter {
            name: "docker-ps".to_string(),
            description: Some("Compact docker ps output".to_string()),
            match_regex: Regex::new(r"^docker\s+ps\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("docker ps: no containers".to_string()),
        },
        // docker-images
        Filter {
            name: "docker-images".to_string(),
            description: Some("Compact docker images output".to_string()),
            match_regex: Regex::new(r"^docker\s+images\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(80),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(20),
            on_empty: Some("docker images: none".to_string()),
        },
        // docker-logs
        Filter {
            name: "docker-logs".to_string(),
            description: Some("Compact docker logs output".to_string()),
            match_regex: Regex::new(r"^docker\s+logs\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: Some(20),
            tail_lines: Some(20),
            max_lines: Some(40),
            on_empty: Some("docker logs: empty".to_string()),
        },
        // ls
        Filter {
            name: "ls".to_string(),
            description: Some("Compact ls output".to_string()),
            match_regex: Regex::new(r"^(?:ls|lsd|eza)\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(80),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(30),
            on_empty: None,
        },
        // df
        Filter {
            name: "df".to_string(),
            description: Some("Compact df output".to_string()),
            match_regex: Regex::new(r"^df\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(80),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(20),
            on_empty: Some("df: ok".to_string()),
        },
        // ps
        Filter {
            name: "ps".to_string(),
            description: Some("Compact ps output".to_string()),
            match_regex: Regex::new(r"^ps\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("ps: no processes".to_string()),
        },
        // du
        Filter {
            name: "du".to_string(),
            description: Some("Compact du output".to_string()),
            match_regex: Regex::new(r"^du\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: Some(20),
            max_lines: Some(30),
            on_empty: Some("du: empty".to_string()),
        },
        // make
        Filter {
            name: "make".to_string(),
            description: Some("Compact make output".to_string()),
            match_regex: Regex::new(r"^make\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^make\[\d+\]: Entering directory",
                r"^make\[\d+\]: Leaving directory",
                r"^make\[1\]: Nothing to be done",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(50),
            on_empty: Some("make: ok".to_string()),
        },
        // tree
        Filter {
            name: "tree".to_string(),
            description: Some("Compact tree output".to_string()),
            match_regex: Regex::new(r"^tree\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("tree: empty".to_string()),
        },
        // curl
        Filter {
            name: "curl".to_string(),
            description: Some("Compact curl output".to_string()),
            match_regex: Regex::new(r"^curl\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: Some(30),
            tail_lines: Some(30),
            max_lines: Some(60),
            on_empty: Some("curl: empty response".to_string()),
        },
        // find/fd
        Filter {
            name: "find".to_string(),
            description: Some("Compact find output".to_string()),
            match_regex: Regex::new(r"^(?:find|fd)\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(50),
            on_empty: Some("find: no results".to_string()),
        },
        // grep/rg
        Filter {
            name: "grep".to_string(),
            description: Some("Compact grep/rg output".to_string()),
            match_regex: Regex::new(r"^(?:rg|grep)\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(40),
            on_empty: Some("grep: no matches".to_string()),
        },
        // pytest
        Filter {
            name: "pytest".to_string(),
            description: Some("Compact pytest output".to_string()),
            match_regex: Regex::new(r"^(?:python[0-9.]*\s+-m\s+)?pytest\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^FAILED ",
                r"^ERROR ",
                r"^PASSED ",
                r"^warnings:",
                r"^=",
                r"^E   ",
                r"^short test summary",
                r"^(passed|failed|error|warning|skipped) \d+",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(50),
            on_empty: Some("pytest: all passed".to_string()),
        },
        // stat
        Filter {
            name: "stat".to_string(),
            description: Some("Compact stat output".to_string()),
            match_regex: Regex::new(r"^stat\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^\s*$",
                r"^  Device:",
                r"^  Inode:",
                r"^  Birth:",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(20),
            on_empty: Some("stat: ok".to_string()),
        },
        // git-branch
        Filter {
            name: "git-branch".to_string(),
            description: Some("Compact git branch output".to_string()),
            match_regex: Regex::new(r"^git\s+branch\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(80),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("git branch: no branches".to_string()),
        },
        // git-show
        Filter {
            name: "git-show".to_string(),
            description: Some("Compact git show output".to_string()),
            match_regex: Regex::new(r"^git\s+show\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: Some(5),
            tail_lines: Some(5),
            max_lines: Some(30),
            on_empty: Some("git show: empty".to_string()),
        },
        // npm/pnpm run
        Filter {
            name: "npm-run".to_string(),
            description: Some("Compact npm/pnpm run output".to_string()),
            match_regex: Regex::new(r"^(?:npm|pnpm|yarn)\s+run\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^\s*$",
                r"^> ",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(50),
            on_empty: Some("npm run: ok".to_string()),
        },
        // npm/pnpm install
        Filter {
            name: "npm-install".to_string(),
            description: Some("Compact npm/pnpm install output".to_string()),
            match_regex: Regex::new(r"^(?:npm|pnpm|yarn)\s+install\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^\s*$",
                r"^added \d+",
                r"^changed \d+",
                r"^removed \d+",
                r"^audited \d+",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("npm install: ok".to_string()),
        },
        // eslint/biome lint
        Filter {
            name: "lint".to_string(),
            description: Some("Compact lint output".to_string()),
            match_regex: Regex::new(r"^(?:eslint|biome)\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^\d+:\d+",
                r"^error ",
                r"^warning ",
                r"^\u{2716}",
                r"^\u{26a0}",
                r"^\u{2717} ",
                r"^\u{2713}",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("lint: clean".to_string()),
        },
        // pre-commit
        Filter {
            name: "pre-commit".to_string(),
            description: Some("Compact pre-commit output".to_string()),
            match_regex: Regex::new(r"^pre-commit\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^\[INFO\]",
                r"^Trim Trailing Whitespace",
                r"^Check Yaml",
                r"^Fix End of Files",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("pre-commit: passed".to_string()),
        },
        // tsc
        Filter {
            name: "tsc".to_string(),
            description: Some("Compact TypeScript compiler output".to_string()),
            match_regex: Regex::new(r"^tsc\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^error TS",
                r"^warning TS",
                r"^Found \d+ error",
                r"^:",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("tsc: no errors".to_string()),
        },
        // wget
        Filter {
            name: "wget".to_string(),
            description: Some("Compact wget output".to_string()),
            match_regex: Regex::new(r"^wget\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(20),
            on_empty: Some("wget: downloaded".to_string()),
        },
        // systemctl-status
        Filter {
            name: "systemctl-status".to_string(),
            description: Some("Compact systemctl status output".to_string()),
            match_regex: Regex::new(r"^systemctl\s+status\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"\u{25cf} ",
                r"^   Active:",
                r"^   Main PID:",
                r"^   CGroup:",
                r"^  ",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("systemctl: inactive".to_string()),
        },
        // terraform-plan
        Filter {
            name: "terraform-plan".to_string(),
            description: Some("Compact terraform plan output".to_string()),
            match_regex: Regex::new(r"^terraform\s+plan\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^Plan: \d+",
                r"^  # ",
                r"^\+ ",
                r"^\- ",
                r"^~ ",
                r"^No changes",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(50),
            on_empty: Some("terraform plan: no changes".to_string()),
        },
        // kubectl-get
        Filter {
            name: "kubectl-get".to_string(),
            description: Some("Compact kubectl get output".to_string()),
            match_regex: Regex::new(r"^kubectl\s+get\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("kubectl: no resources".to_string()),
        },
        // kubectl-logs
        Filter {
            name: "kubectl-logs".to_string(),
            description: Some("Compact kubectl logs output".to_string()),
            match_regex: Regex::new(r"^kubectl\s+logs\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: Some(20),
            tail_lines: Some(20),
            max_lines: Some(40),
            on_empty: Some("kubectl logs: empty".to_string()),
        },
        // helm
        Filter {
            name: "helm".to_string(),
            description: Some("Compact helm output".to_string()),
            match_regex: Regex::new(r"^helm\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: Some(1),
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("helm: ok".to_string()),
        },
        // gradle
        Filter {
            name: "gradle".to_string(),
            description: Some("Compact gradle output".to_string()),
            match_regex: Regex::new(r"^gradle\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^> Task ",
                r"^BUILD SUCCESSFUL",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("gradle: ok".to_string()),
        },
        // maven
        Filter {
            name: "maven".to_string(),
            description: Some("Compact maven output".to_string()),
            match_regex: Regex::new(r"^mvn\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^\[INFO\] --- ",
                r"^\[INFO\] Building ",
                r"^\[INFO\] Reactor Summary",
                r"^\[INFO\] BUILD SUCCESS",
                r"^\[INFO\] Total time",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(40),
            on_empty: Some("mvn: ok".to_string()),
        },
        // ruff
        Filter {
            name: "ruff".to_string(),
            description: Some("Compact ruff output".to_string()),
            match_regex: Regex::new(r"^ruff\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^.+:\d+:\d+:",
                r"^Found \d+",
                r"^error",
                r"^warning",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("ruff: clean".to_string()),
        },
        // mypy
        Filter {
            name: "mypy".to_string(),
            description: Some("Compact mypy output".to_string()),
            match_regex: Regex::new(r"^mypy\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^.+:\d+: error:",
                r"^.+:\d+: warning:",
                r"^Found \d+ error",
                r"^Success: no issues",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("mypy: clean".to_string()),
        },
        // rsync
        Filter {
            name: "rsync".to_string(),
            description: Some("Compact rsync output".to_string()),
            match_regex: Regex::new(r"^rsync\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^sending incremental file list",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: Some(5),
            max_lines: Some(30),
            on_empty: Some("rsync: ok".to_string()),
        },
        // ping
        Filter {
            name: "ping".to_string(),
            description: Some("Compact ping output".to_string()),
            match_regex: Regex::new(r"^ping\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^PING ",
                r"^--- ",
                r"^rtt min/avg/max",
                r"^\d+ packets transmitted",
                r"^time ",
            ]).unwrap()),
            truncate_lines_at: Some(100),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(10),
            on_empty: Some("ping: no response".to_string()),
        },
        // jq
        Filter {
            name: "jq".to_string(),
            description: Some("Compact jq output".to_string()),
            match_regex: Regex::new(r"^jq\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(40),
            on_empty: Some("jq: null".to_string()),
        },
        // gcc
        Filter {
            name: "gcc".to_string(),
            description: Some("Compact gcc output".to_string()),
            match_regex: Regex::new(r"^gcc\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: None,
            keep_lines: Some(RegexSet::new([
                r"^error:",
                r"^warning:",
                r"^note:",
                r"^\d+ \|",
            ]).unwrap()),
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: Some(3),
            max_lines: Some(40),
            on_empty: Some("gcc: ok".to_string()),
        },
        // ssh
        Filter {
            name: "ssh".to_string(),
            description: Some("Compact ssh output".to_string()),
            match_regex: Regex::new(r"^ssh\b").unwrap(),
            strip_ansi: true,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^The authenticity of host",
                r"^Are you sure you want to continue",
                r"^Warning: Permanently added",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: Some(120),
            head_lines: None,
            tail_lines: None,
            max_lines: Some(30),
            on_empty: Some("ssh: connected".to_string()),
        },
    ]
}

/// Load a filter from a TOML file.
pub fn load_filter_from_toml(path: &std::path::Path) -> anyhow::Result<Filter> {
    let content = std::fs::read_to_string(path)?;
    let doc: toml::Value = toml::from_str(&content)?;

    let (name, filter_obj) = doc
        .get("filter")
        .and_then(|v| v.as_table())
        .and_then(|t| t.iter().next())
        .ok_or_else(|| anyhow::anyhow!("TOML must have a [filter.NAME] section"))?;

    let match_pattern = filter_obj
        .get("match_regex")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("filter must have match_regex"))?;

    let mut strip_lines_patterns = Vec::new();
    if let Some(arr) = filter_obj.get("strip_lines").and_then(|v| v.as_array()) {
        for v in arr {
            if let Some(s) = v.as_str() {
                strip_lines_patterns.push(s.to_string());
            }
        }
    }

    let mut keep_lines_patterns = Vec::new();
    if let Some(arr) = filter_obj.get("keep_lines").and_then(|v| v.as_array()) {
        for v in arr {
            if let Some(s) = v.as_str() {
                keep_lines_patterns.push(s.to_string());
            }
        }
    }

    let strip_lines = if strip_lines_patterns.is_empty() {
        None
    } else {
        Some(RegexSet::new(&strip_lines_patterns)?)
    };
    let keep_lines = if keep_lines_patterns.is_empty() {
        None
    } else {
        Some(RegexSet::new(&keep_lines_patterns)?)
    };

    Ok(Filter {
        name: name.to_string(),
        description: filter_obj.get("description").and_then(|v| v.as_str()).map(String::from),
        match_regex: Regex::new(match_pattern)?,
        strip_ansi: filter_obj.get("strip_ansi").and_then(|v| v.as_bool()).unwrap_or(false),
        replacements: Vec::new(),
        strip_lines,
        keep_lines,
        truncate_lines_at: filter_obj.get("truncate_lines_at").and_then(|v| v.as_integer()).map(|n| n as usize),
        head_lines: filter_obj.get("head_lines").and_then(|v| v.as_integer()).map(|n| n as usize),
        tail_lines: filter_obj.get("tail_lines").and_then(|v| v.as_integer()).map(|n| n as usize),
        max_lines: filter_obj.get("max_lines").and_then(|v| v.as_integer()).map(|n| n as usize),
        on_empty: filter_obj.get("on_empty").and_then(|v| v.as_str()).map(String::from),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_ansi() {
        let input = "\x1b[31mError\x1b[0m";
        assert_eq!(strip_ansi(input), "Error");
    }

    #[test]
    fn test_filter_strip_lines() {
        let input = "On branch main\nnothing to commit\n M file.txt\n\n";
        let filter = Filter {
            name: "test".to_string(),
            description: None,
            match_regex: Regex::new(r"^test").unwrap(),
            strip_ansi: false,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([
                r"^On branch",
                r"^nothing to commit",
                r"^\s*$",
            ]).unwrap()),
            keep_lines: None,
            truncate_lines_at: None,
            head_lines: None,
            tail_lines: None,
            max_lines: None,
            on_empty: None,
        };
        let result = filter.apply(input);
        assert!(result.contains("M file.txt"));
        assert!(!result.contains("On branch"));
    }

    #[test]
    fn test_filter_max_lines() {
        let input = (1..=100)
            .map(|i| format!("line {}", i))
            .collect::<Vec<_>>()
            .join("\n");
        let filter = Filter {
            name: "test".to_string(),
            description: None,
            match_regex: Regex::new(r"^test").unwrap(),
            strip_ansi: false,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: None,
            head_lines: None,
            tail_lines: None,
            max_lines: Some(10),
            on_empty: None,
        };
        let result = filter.apply(&input);
        assert_eq!(result.lines().count(), 10);
    }

    #[test]
    fn test_filter_on_empty() {
        let filter = Filter {
            name: "test".to_string(),
            description: None,
            match_regex: Regex::new(r"^test").unwrap(),
            strip_ansi: false,
            replacements: vec![],
            strip_lines: Some(RegexSet::new([r"^\.*$"]).unwrap()),
            keep_lines: None,
            truncate_lines_at: None,
            head_lines: None,
            tail_lines: None,
            max_lines: None,
            on_empty: Some("empty!".to_string()),
        };
        let result = filter.apply("");
        assert_eq!(result, "empty!");
    }

    #[test]
    fn test_filter_truncate_lines() {
        let input = "short line\nthis is a very long line that should be truncated\nmedium";
        let filter = Filter {
            name: "test".to_string(),
            description: None,
            match_regex: Regex::new(r"^test").unwrap(),
            strip_ansi: false,
            replacements: vec![],
            strip_lines: None,
            keep_lines: None,
            truncate_lines_at: Some(20),
            head_lines: None,
            tail_lines: None,
            max_lines: None,
            on_empty: None,
        };
        let result = filter.apply(input);
        assert!(result.lines().nth(1).unwrap().len() <= 20);
    }
}

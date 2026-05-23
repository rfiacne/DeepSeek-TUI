mod config;
mod matcher;
mod pipeline;

pub use config::RtkConfig;
pub use matcher::{CommandMatcher, MatchResult};
pub use pipeline::Filter;

/// Result of applying RTK compression
#[derive(Debug, Clone)]
pub struct RtkResult {
    pub stdout: String,
    pub stderr: String,
    pub original_stdout_len: usize,
    pub original_stderr_len: usize,
    pub compressed: bool,
    pub filter_name: Option<String>,
    pub tokens_saved: u32,
}

/// Main RTK filter engine
pub struct RtkFilter {
    matcher: CommandMatcher,
    filters: Vec<pipeline::Filter>,
}

impl RtkFilter {
    /// Create with default built-in filters.
    pub fn new(config: Option<&RtkConfig>) -> anyhow::Result<Self> {
        let passthrough = config.and_then(|c| c.passthrough.clone());
        let matcher = CommandMatcher::new(passthrough);

        let mut filters = Vec::new();

        // Load built-in filters
        for builtin in pipeline::builtin_filters() {
            filters.push(builtin);
        }

        // Load custom filters from filters_dir if configured
        if let Some(dir) = config.and_then(|c| c.filters_dir.clone()) {
            let dir = shellexpand::tilde(&dir).to_string();
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e == "toml") {
                        match pipeline::load_filter_from_toml(&path) {
                            Ok(f) => filters.push(f),
                            Err(e) => tracing::warn!(
                                "Failed to load RTK filter {}: {}",
                                path.display(),
                                e
                            ),
                        }
                    }
                }
            }
        }

        Ok(Self { matcher, filters })
    }

    /// Check if a command matches any RTK filter.
    pub fn match_command(&self, command: &str) -> Option<MatchResult> {
        self.matcher.match_command(command)
    }

    /// Apply RTK compression to command output.
    pub fn apply(&self, command: &str, stdout: &str, stderr: &str) -> RtkResult {
        let original_stdout_len = stdout.len();
        let original_stderr_len = stderr.len();

        if let Some(match_result) = self.matcher.match_command(command) {
            // Find the matching filter
            if let Some(filter) = self
                .filters
                .iter()
                .find(|f| f.name == match_result.filter_name)
            {
                let compressed_stdout = filter.apply(stdout);
                let tokens_saved =
                    estimate_tokens_saved(original_stdout_len, compressed_stdout.len());

                return RtkResult {
                    stdout: compressed_stdout,
                    stderr: stderr.to_string(),
                    original_stdout_len,
                    original_stderr_len,
                    compressed: true,
                    filter_name: Some(match_result.filter_name),
                    tokens_saved,
                };
            }
        }

        // Passthrough: no filter matched
        RtkResult {
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
            original_stdout_len,
            original_stderr_len,
            compressed: false,
            filter_name: None,
            tokens_saved: 0,
        }
    }
}

/// Rough token estimation: ~4 chars per token for code/text.
fn estimate_tokens_saved(original: usize, compressed: usize) -> u32 {
    if compressed >= original {
        return 0;
    }
    ((original - compressed) / 4) as u32
}

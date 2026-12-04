#![deny(missing_docs)]

//! lint-staged-style pre-commit automation: TOML config with glob
//! task groups, git staged-file plumbing with stashing and partial
//! staging, command chunking, hook shims and a reporting runner.

/// Config file discovery, hooks, options and task groups.
pub mod config;
/// Git repository queries and staging operations.
pub mod git;
/// Glob patterns for matching staged files.
pub mod glob;
/// Hook shim generation and installation.
pub mod hooks;
/// The hook runner and its reports.
pub mod runner;
/// Command parsing, chunking and execution.
pub mod tasks;

pub use config::{CONFIG_FILES, Config, ConfigError, Hook, HookOptions, TOOL_SECTION, TaskGroup};
pub use git::{GitError, GitRepo, StagedFile};
pub use glob::{Glob, GlobError, GlobOptions, is_match};
pub use hooks::{DEFAULT_HOOKS_DIR, HOOKS_PATH_KEY};
pub use runner::{RunReport, Step, StepStatus, TaskReport, relative_to, run_hook};
pub use tasks::{
    CommandResult, Executor, ProcessExecutor, TaskCommand, chunk_files, default_max_arg_length,
    parse_command, substitute_hook_args, task_command,
};

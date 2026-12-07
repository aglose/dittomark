//! dittomark: detekt's and Android lint's rules as one fast check.
//!
//! One library, no dependencies. `kotlin` and `xml` turn files into flat syntax trees; `rules` are
//! the checks, each reporting what the detekt rule or lint issue of the same id reports; `engine`
//! runs every rule over every file in a single pass per file, on every core; `baseline` and
//! `report` decide what is new and say so.

pub mod api;
pub mod baseline;
pub mod baseline_import;
pub mod catalog;
pub mod classpath;
pub mod cli;
pub mod config;
pub mod custom;
pub mod editorconfig;
pub mod engine;
pub mod glob;
pub mod image;
pub mod import;
pub mod init;
pub mod java;
pub mod kotlin;
pub mod lintopts;
pub mod model;
pub mod oracle;
pub mod paths;
pub mod plugin;
pub mod project;
pub mod regex;
pub mod report;
pub mod rules;
pub mod sem;
pub mod signature;
pub mod targets;
pub mod xml;
pub mod yaml;
#[cfg(test)]
mod test_support;

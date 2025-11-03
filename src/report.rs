//! purpose: holds all the cool data about what we found in the project
//! params: none, this is a module
//! args: none
//! raise: none, just structs
//! returns: data types we can use everywhere

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// purpose: the main report that tells you everything about your dependencies
/// params: none, it's a struct
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: String,
    pub tool: ToolInfo,
    pub workspace_root: String,
    pub summary: Summary,
    pub diagnostics: Diagnostics,
    pub graph: DependencyGraph,
    pub suggestions: Vec<Suggestion>,
}

/// purpose: tells you which tool made this report and what version
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub version: String,
}

/// purpose: quick numbers about how many dependencies you have
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub total_dependencies: usize,
    pub unique_crates: usize,
    pub duplicate_crates: usize,
}

/// purpose: all the problems and interesting stuff we found
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostics {
    pub duplicates: Vec<DuplicateGroup>,
    pub vulnerabilities: Vec<Vulnerability>,
    pub licenses: LicenseInfo,
    pub heavy: Vec<HeavyCrate>,
}

/// purpose: when you have the same crate but different versions
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub name: String,
    pub versions: Vec<String>,
    pub edges: Vec<(String, String)>, // (from, to) pairs
}

/// purpose: a security problem in one of your crates
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vulnerability {
    pub package: String,
    pub version: String,
    pub id: String,
    pub title: String,
    pub severity: String,
    pub url: Option<String>,
}

/// purpose: info about all the licenses your dependencies use
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseInfo {
    pub by_id: HashMap<String, usize>,
    pub violations: Vec<LicenseViolation>,
}

/// purpose: when a crate uses a license you said you don't want
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseViolation {
    pub package: String,
    pub license: String,
    pub policy: String, // "deny" or "warn"
}

/// purpose: a crate that's really big or has lots of dependencies
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeavyCrate {
    pub package: String,
    pub score: f64,
    pub reasons: Vec<String>,
}

/// purpose: the graph showing how all your crates connect to each other
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// purpose: one crate in the graph
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: usize,
    pub name: String,
    pub version: String,
    pub kind: String, // "root" for workspace members, "normal" for dependencies
}

/// purpose: a connection from one crate to another
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: usize,
    pub to: usize,
    pub kind: String, // "normal", "dev", "build"
}

/// purpose: a helpful tip about what you could fix
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub kind: String,   // "unify", "upgrade", "remove", etc
    pub detail: String, // human-readable explanation
}

impl Report {
    /// purpose: make a new empty report with default values
    /// params: workspace_root -> where the project lives
    /// args: none
    /// raise: none
    /// returns: a fresh report ready to fill with data
    pub fn new(workspace_root: String) -> Self {
        Self {
            schema_version: "1.0".to_string(),
            tool: ToolInfo {
                name: "dep-insight".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            workspace_root,
            summary: Summary {
                total_dependencies: 0,
                unique_crates: 0,
                duplicate_crates: 0,
            },
            diagnostics: Diagnostics {
                duplicates: vec![],
                vulnerabilities: vec![],
                licenses: LicenseInfo {
                    by_id: HashMap::new(),
                    violations: vec![],
                },
                heavy: vec![],
            },
            graph: DependencyGraph {
                nodes: vec![],
                edges: vec![],
            },
            suggestions: vec![],
        }
    }
}

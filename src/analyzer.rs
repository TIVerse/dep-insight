//! purpose: build the dependency graph and find cool patterns in it
//! params: none, this is a module
//! args: none
//! raise: none
//! returns: analysis functions

use crate::parser::ProjectMetadata;
use crate::report::*;
use anyhow::Result;
use cargo_metadata::{DependencyKind, PackageId};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use std::collections::HashMap;

/// purpose: holds the dependency graph and can analyze it
/// params: none
/// args: none
/// raise: none
/// returns: none
pub struct DependencyAnalyzer {
    graph: DiGraph<PackageNode, DependencyEdge>,
    #[allow(dead_code)]
    package_to_node: HashMap<PackageId, NodeIndex>,
}

/// purpose: info about one package in the graph
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone)]
struct PackageNode {
    #[allow(dead_code)]
    id: PackageId,
    name: String,
    version: String,
    is_root: bool,
}

/// purpose: info about a dependency connection between packages
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone)]
struct DependencyEdge {
    kind: DependencyKind,
}

impl DependencyAnalyzer {
    /// purpose: build a new analyzer from project metadata
    /// params: metadata -> the cargo metadata we loaded
    /// args: none
    /// raise: error if something goes wrong building the graph
    /// returns: an analyzer ready to find patterns
    pub fn new(metadata: &ProjectMetadata) -> Result<Self> {
        let mut graph = DiGraph::new();
        let mut package_to_node = HashMap::new();

        // add all packages as nodes
        for package in &metadata.metadata.packages {
            let node = PackageNode {
                id: package.id.clone(),
                name: package.name.clone(),
                version: package.version.to_string(),
                is_root: metadata.is_root_package(&package.id),
            };
            let idx = graph.add_node(node);
            package_to_node.insert(package.id.clone(), idx);
        }

        // add all dependencies as edges using resolve graph
        if let Some(resolve) = &metadata.metadata.resolve {
            for node in &resolve.nodes {
                if let Some(from_idx) = package_to_node.get(&node.id) {
                    for dep in &node.deps {
                        if let Some(to_idx) = package_to_node.get(&dep.pkg) {
                            // Determine kind: prioritize Dev > Build > Normal
                            let kind = if dep
                                .dep_kinds
                                .iter()
                                .any(|k| k.kind == DependencyKind::Development)
                            {
                                DependencyKind::Development
                            } else if dep
                                .dep_kinds
                                .iter()
                                .any(|k| k.kind == DependencyKind::Build)
                            {
                                DependencyKind::Build
                            } else {
                                DependencyKind::Normal
                            };

                            let edge = DependencyEdge { kind };
                            graph.add_edge(*from_idx, *to_idx, edge);
                        }
                    }
                }
            }
        } else {
            tracing::warn!("no resolve graph available, dependency edges may be incomplete");
        }

        Ok(Self {
            graph,
            package_to_node,
        })
    }

    /// purpose: turn the graph into something we can put in a report
    /// params: none
    /// args: none
    /// raise: none
    /// returns: graph structure with nodes and edges
    pub fn to_report_graph(&self) -> DependencyGraph {
        let mut nodes = vec![];
        let mut node_to_id = HashMap::new();

        // create nodes with sequential ids
        for (idx, node) in self.graph.node_indices().zip(self.graph.raw_nodes()) {
            let id = nodes.len();
            node_to_id.insert(idx, id);

            nodes.push(GraphNode {
                id,
                name: node.weight.name.clone(),
                version: node.weight.version.clone(),
                kind: if node.weight.is_root {
                    "root".to_string()
                } else {
                    "normal".to_string()
                },
            });
        }

        // create edges
        let mut edges = vec![];
        for edge in self.graph.edge_references() {
            let from = node_to_id[&edge.source()];
            let to = node_to_id[&edge.target()];

            let kind = match edge.weight().kind {
                DependencyKind::Normal => "normal",
                DependencyKind::Development => "dev",
                DependencyKind::Build => "build",
                _ => "unknown",
            };

            edges.push(GraphEdge {
                from,
                to,
                kind: kind.to_string(),
            });
        }

        DependencyGraph { nodes, edges }
    }

    /// purpose: find packages that are really heavy with lots of dependencies
    /// params: max_results -> how many heavy crates to return
    /// args: none
    /// raise: none
    /// returns: list of the heaviest crates
    pub fn find_heavy_crates(&self, max_results: usize) -> Vec<HeavyCrate> {
        let mut scored: Vec<_> = self
            .graph
            .node_indices()
            .filter_map(|idx| {
                let node = &self.graph[idx];
                if node.is_root {
                    return None; // skip our own packages
                }

                // calculate score based on degree
                let in_degree = self
                    .graph
                    .neighbors_directed(idx, petgraph::Direction::Incoming)
                    .count();
                let out_degree = self
                    .graph
                    .neighbors_directed(idx, petgraph::Direction::Outgoing)
                    .count();

                let score = (in_degree as f64 * 0.3) + (out_degree as f64 * 0.7);

                let mut reasons = vec![];
                if out_degree > 10 {
                    reasons.push(format!("has {} dependencies", out_degree));
                }
                if in_degree > 5 {
                    reasons.push(format!("used by {} other crates", in_degree));
                }

                if reasons.is_empty() {
                    reasons.push("large transitive graph".to_string());
                }

                Some(HeavyCrate {
                    package: format!("{} {}", node.name, node.version),
                    score,
                    reasons,
                })
            })
            .collect();

        scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        scored.truncate(max_results);
        scored
    }

    /// purpose: count how many total dependencies we have
    /// params: none
    /// args: none
    /// raise: none
    /// returns: number of dependency packages
    pub fn total_dependencies(&self) -> usize {
        // Count only non-root packages to better reflect third-party deps
        self.graph
            .node_indices()
            .filter(|&idx| !self.graph[idx].is_root)
            .count()
    }
}

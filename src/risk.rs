//! purpose: check for security problems and license issues
//! params: none, this is a module
//! args: none
//! raise: none
//! returns: risk checking functions

use crate::config::{AuditConfig, LicenseConfig};
use crate::parser::ProjectMetadata;
use crate::report::{LicenseInfo, LicenseViolation, Vulnerability};
use anyhow::Result;
use spdx::{Expression, LicenseItem};
use std::collections::HashMap;

/// purpose: check all licenses and find any that violate our policy
/// params: metadata -> project info, config -> license rules
/// args: none
/// raise: none
/// returns: info about licenses and violations
pub fn check_licenses(metadata: &ProjectMetadata, config: &LicenseConfig) -> LicenseInfo {
    let mut by_id: HashMap<String, usize> = HashMap::new();
    let mut violations = vec![];

    for package in &metadata.metadata.packages {
        // skip workspace members
        if metadata.is_root_package(&package.id) {
            continue;
        }

        // count licenses and evaluate policy
        if let Some(license) = &package.license {
            *by_id.entry(license.clone()).or_insert(0) += 1;

            if let Some(policy) = evaluate_license_policy(license, config) {
                violations.push(LicenseViolation {
                    package: format!("{} {}", package.name, package.version),
                    license: license.clone(),
                    policy: policy.to_string(),
                });
            }
        } else {
            // no license specified
            *by_id.entry("UNKNOWN".to_string()).or_insert(0) += 1;
        }
    }

    LicenseInfo { by_id, violations }
}

/// purpose: scan for security vulnerabilities using rustsec database
/// params: metadata -> project info
/// args: requires 'audit' feature to be enabled
/// raise: error if can't load rustsec db
/// returns: list of vulnerabilities found
#[cfg(feature = "audit")]
pub fn check_vulnerabilities(
    metadata: &ProjectMetadata,
    audit: &AuditConfig,
) -> Result<Vec<Vulnerability>> {
    use cargo_lock::Lockfile;
    use rustsec::database::Query;
    use rustsec::Database;

    let mut vulns = vec![];

    // respect offline mode: if fetch is disabled, skip
    if !audit.fetch {
        tracing::info!("audit.fetch=false; skipping vulnerability database fetch and check");
        return Ok(vulns);
    }

    // load cargo.lock
    let lockfile_path = metadata.metadata.workspace_root.join("Cargo.lock");
    if !lockfile_path.exists() {
        tracing::warn!("no cargo.lock found, can't check for vulnerabilities");
        return Ok(vulns);
    }

    let lockfile = Lockfile::load(&lockfile_path)?;

    // load rustsec database (this might fetch updates if configured)
    let db = Database::fetch()?;

    // check each package
    for package in &lockfile.packages {
        // create query for this package
        let query = Query::crate_scope()
            .package_name(package.name.clone())
            .package_version(package.version.clone());

        let advisories = db.query(&query);

        for advisory in advisories {
            vulns.push(Vulnerability {
                package: package.name.to_string(),
                version: package.version.to_string(),
                id: advisory.id().to_string(),
                title: advisory.metadata.title.clone(),
                severity: "UNKNOWN".to_string(), // rustsec 0.29 doesn't expose severity in metadata
                url: advisory.metadata.url.as_ref().map(|u| u.to_string()),
            });
        }
    }

    Ok(vulns)
}

/// purpose: stub when audit feature isn't enabled
/// params: metadata -> project info (unused)
/// args: none
/// raise: none
/// returns: empty list since we can't check
#[cfg(not(feature = "audit"))]
pub fn check_vulnerabilities(
    _metadata: &ProjectMetadata,
    _audit: &AuditConfig,
) -> Result<Vec<Vulnerability>> {
    tracing::info!("audit feature not enabled, skipping vulnerability check");
    Ok(vec![])
}

/// purpose: evaluate an SPDX license expression against policy
/// note: improved handling of SPDX expressions with proper parser
fn evaluate_license_policy(expr: &str, config: &LicenseConfig) -> Option<&'static str> {
    // Try to parse as SPDX expression
    let expression = match Expression::parse(expr) {
        Ok(expr) => expr,
        Err(_) => {
            // If parsing fails, fall back to simple string checking
            tracing::debug!("failed to parse license expression: {}", expr);
            if config.deny.iter().any(|d| d.as_str() == expr) {
                return Some("deny");
            }
            if config.warn.iter().any(|w| w.as_str() == expr) {
                return Some("warn");
            }
            return None;
        }
    };

    // Extract all license IDs from requirements
    let license_ids: Vec<&str> = expression
        .requirements()
        .map(|req| match &req.req.license {
            LicenseItem::Spdx { id, .. } => id.name,
            LicenseItem::Other { lic_ref, .. } => lic_ref.as_ref(),
        })
        .collect();

    // Simple heuristic: check if expression contains operators
    let has_or = expr.contains(" OR ");
    let has_and = expr.contains(" AND ");

    if has_or {
        // OR: allow if ANY license is not denied
        let any_allowed = license_ids
            .iter()
            .any(|id| !config.deny.iter().any(|d| d.as_str() == *id));
        if !any_allowed {
            return Some("deny");
        }
        // Check for warnings
        if license_ids
            .iter()
            .any(|id| config.warn.iter().any(|w| w.as_str() == *id))
        {
            return Some("warn");
        }
        return None;
    }

    if has_and {
        // AND: deny if ANY license is denied
        if license_ids
            .iter()
            .any(|id| config.deny.iter().any(|d| d.as_str() == *id))
        {
            return Some("deny");
        }
        if license_ids
            .iter()
            .any(|id| config.warn.iter().any(|w| w.as_str() == *id))
        {
            return Some("warn");
        }
        return None;
    }

    // Single license
    if let Some(id) = license_ids.first() {
        if config.deny.iter().any(|d| d.as_str() == *id) {
            return Some("deny");
        }
        if config.warn.iter().any(|w| w.as_str() == *id) {
            return Some("warn");
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn license_or_allows_non_denied() {
        // Note: SPDX parser normalizes "GPL-3.0-only" to "GPL-3.0"
        let config = LicenseConfig {
            deny: vec!["GPL-3.0".into()],
            warn: vec![],
        };
        assert_eq!(
            evaluate_license_policy("MIT OR GPL-3.0-only", &config),
            None
        );
        assert_eq!(
            evaluate_license_policy("GPL-3.0-only OR MIT", &config),
            None
        );
        assert_eq!(
            evaluate_license_policy("GPL-3.0-only", &config),
            Some("deny")
        );
    }

    #[test]
    fn license_and_denies_if_any_denied() {
        // Note: SPDX parser normalizes "GPL-3.0-only" to "GPL-3.0"
        let config = LicenseConfig {
            deny: vec!["GPL-3.0".into()],
            warn: vec![],
        };
        assert_eq!(
            evaluate_license_policy("MIT AND GPL-3.0-only", &config),
            Some("deny")
        );
    }

    #[test]
    fn license_warns_when_warn_list_present() {
        // Note: SPDX parser normalizes "LGPL-2.1-only" to "LGPL-2.1"
        let config = LicenseConfig {
            deny: vec![],
            warn: vec!["LGPL-2.1".into()],
        };
        assert_eq!(
            evaluate_license_policy("MIT OR LGPL-2.1-only", &config),
            Some("warn")
        );
        assert_eq!(
            evaluate_license_policy("LGPL-2.1-only", &config),
            Some("warn")
        );
    }
}

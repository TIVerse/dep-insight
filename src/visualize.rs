//! purpose: make pretty html graphs you can open in your browser
//! params: none, this is a module
//! args: none
//! raise: none
//! returns: visualization functions

use crate::report::Report;
use anyhow::{Context, Result};
use std::path::Path;

#[cfg(feature = "web")]
use rust_embed::RustEmbed;

#[cfg(feature = "web")]
#[derive(RustEmbed)]
#[folder = "assets/web/"]
struct WebAssets;

/// purpose: generate a standalone html file with the dependency graph
/// params: report -> the analysis results, output_path -> where to save the html
/// args: none
/// raise: error if can't write file or missing web assets
/// returns: nothing, but creates the html file
pub fn generate_html<P: AsRef<Path>>(report: &Report, output_path: P) -> Result<String> {
    let output_path = output_path.as_ref();

    #[cfg(feature = "web")]
    {
        // load html template from embedded assets
        let template =
            WebAssets::get("index.html").context("missing index.html in embedded assets")?;
        let template_str =
            std::str::from_utf8(template.data.as_ref()).context("index.html is not valid utf-8")?;

        // serialize report to json
        let report_json = serde_json::to_string_pretty(report)?;
        // escape closing script, style tags and comment openers to avoid breaking out of the JSON script tag
        let report_json_escaped = report_json
            .replace("</script", "<\\/script")
            .replace("</style", "<\\/style")
            .replace("<!--", "<\\!--");

        // inject json into template (raw JSON is safe in type="application/json")
        let html = template_str.replace(
            "<!-- REPORT_DATA -->",
            &format!(
                "<script id=\"report-data\" type=\"application/json\">{}</script>",
                report_json_escaped
            ),
        );

        // write to file
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(output_path, html)
            .with_context(|| format!("failed to write html to {}", output_path.display()))?;

        // write supporting assets next to HTML (d3.v7.min.js, app.js, style.css)
        if let Some(parent) = output_path.parent() {
            if let Some(d3_js) = WebAssets::get("d3.v7.min.js") {
                std::fs::write(parent.join("d3.v7.min.js"), d3_js.data.as_ref()).with_context(
                    || format!("failed to write {}", parent.join("d3.v7.min.js").display()),
                )?;
            }
            if let Some(app_js) = WebAssets::get("app.js") {
                std::fs::write(parent.join("app.js"), app_js.data.as_ref()).with_context(|| {
                    format!("failed to write {}", parent.join("app.js").display())
                })?;
            }
            if let Some(style_css) = WebAssets::get("style.css") {
                std::fs::write(parent.join("style.css"), style_css.data.as_ref()).with_context(
                    || format!("failed to write {}", parent.join("style.css").display()),
                )?;
            }
        }

        Ok(output_path.to_string_lossy().to_string())
    }

    #[cfg(not(feature = "web"))]
    {
        anyhow::bail!("web feature not enabled, can't generate html");
    }
}

/// purpose: open the html file in the user's default browser
/// params: path -> where the html file is
/// args: none
/// raise: error if can't open browser
/// returns: nothing, but opens a browser window
pub fn open_in_browser<P: AsRef<Path>>(path: P) -> Result<()> {
    let path = path.as_ref();
    open::that(path).with_context(|| format!("failed to open browser for {}", path.display()))?;
    Ok(())
}

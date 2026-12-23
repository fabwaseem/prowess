// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What is installed as a bill of materials, in the two formats that other
//! tools read: CycloneDX 1.6 and SPDX 2.3.

use super::App;
use crate::args::BomFormat;
use crate::failure::{Failure, Outcome};
use prowess_core::sha256_hex;
use prowess_engine::{Component, PartOf, now};
use serde_json::{Value, json};
use std::path::Path;

impl App<'_> {
    pub fn bom(
        &self,
        format: BomFormat,
        out: Option<&Path>,
        global: bool,
    ) -> Result<Outcome, Failure> {
        let parts = self.engine.parts_list(&self.scope(global)?)?;
        let document = match format {
            BomFormat::Cyclonedx => cyclonedx(&parts, &now()),
            BomFormat::Spdx => spdx(&parts, &now()),
        };
        let mut text = serde_json::to_string_pretty(&document).expect("can always be written");
        text.push('\n');
        if let Some(file) = out {
            let failed =
                |error| Failure::new("io", format!("could not write {}: {error}", file.display()));
            std::fs::write(file, &text).map_err(failed)?;
            let count = parts.len();
            self.ui
                .say(format!("Wrote {count} entries to {}.", file.display()));
        } else {
            self.ui.data(text.trim_end());
        }
        Outcome::ok(json!({ "entries": parts.len(), "document": document }))
    }
}

fn kind(part: &Component) -> &'static str {
    match part.kind {
        PartOf::Skill => "skill",
        PartOf::Server => "mcp-server",
        PartOf::Plugin => "plugin",
    }
}

/// Unlike all others in the same list, and the same in the next one.
fn reference(part: &Component) -> String {
    let id = serde_json::to_vec(part).expect("can always be written");
    format!("{}-{}", kind(part), &sha256_hex(&id)[..16])
}

fn details(part: &Component) -> Vec<(&'static str, String)> {
    let all = [
        ("prowess:kind", Some(kind(part).to_string())),
        ("prowess:agent", part.agent.clone()),
        ("prowess:revision", part.revision.clone()),
        ("prowess:checksum", part.checksum.clone()),
    ];
    let all = all.into_iter();
    all.filter_map(|(name, value)| Some((name, value?)))
        .collect()
}

fn cyclonedx(parts: &[Component], time: &str) -> Value {
    let (away, here): (Vec<_>, Vec<_>) = parts.iter().partition(|part| part.address.is_some());
    let common = |part: &Component| {
        let properties = details(part).into_iter();
        let properties = properties.map(|(name, value)| json!({ "name": name, "value": value }));
        json!({
            "bom-ref": reference(part),
            "name": part.name,
            "properties": properties.collect::<Vec<_>>(),
        })
    };
    let component = |part: &&Component| {
        let mut one = common(part);
        // Instructions are data as well, but most have programs with them.
        one["type"] = json!("application");
        if let Some(version) = &part.version {
            one["version"] = json!(version);
        }
        if let Some(purl) = &part.purl {
            one["purl"] = json!(purl);
        }
        if let Some(source) = &part.source {
            one["externalReferences"] = json!([{ "type": "vcs", "url": source }]);
        }
        one
    };
    let service = |part: &&Component| {
        let mut one = common(part);
        one["endpoints"] = json!([part.address]);
        one
    };
    json!({
        "$schema": "http://cyclonedx.org/schema/bom-1.6.schema.json",
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {
            "timestamp": time,
            "tools": { "components": [{
                "type": "application",
                "name": "prowess",
                "version": env!("CARGO_PKG_VERSION"),
            }] },
        },
        "components": here.iter().map(component).collect::<Vec<_>>(),
        "services": away.iter().map(service).collect::<Vec<_>>(),
    })
}

fn spdx(parts: &[Component], time: &str) -> Value {
    let package = |part: &Component| {
        let about = details(part).into_iter();
        let mut about: Vec<String> = about
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        about.extend(
            part.address
                .as_ref()
                .map(|address| format!("address={address}")),
        );
        let source = part.source.as_deref().unwrap_or("NOASSERTION");
        let place = match (&part.revision, source) {
            (Some(revision), source) if source.starts_with("https://github.com/") => {
                format!("git+{source}@{revision}")
            }
            _ => source.into(),
        };
        let mut one = json!({
            "SPDXID": format!("SPDXRef-{}", reference(part)),
            "name": part.name,
            "downloadLocation": place,
            "filesAnalyzed": false,
            "licenseConcluded": "NOASSERTION",
            "licenseDeclared": "NOASSERTION",
            "copyrightText": "NOASSERTION",
            "comment": about.join("\n"),
        });
        if let Some(version) = &part.version {
            one["versionInfo"] = json!(version);
        }
        if let Some(purl) = &part.purl {
            one["externalRefs"] = json!([{
                "referenceCategory": "PACKAGE-MANAGER",
                "referenceType": "purl",
                "referenceLocator": purl,
            }]);
        }
        one
    };
    let packages: Vec<Value> = parts.iter().map(package).collect();
    let id = serde_json::to_vec(&(&packages, time)).expect("can always be written");
    let relations: Vec<Value> = packages
        .iter()
        .map(|package| {
            json!({
                "spdxElementId": "SPDXRef-DOCUMENT",
                "relationshipType": "DESCRIBES",
                "relatedSpdxElement": package["SPDXID"],
            })
        })
        .collect();
    json!({
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": "SPDXRef-DOCUMENT",
        "name": "ai-agent-extensions",
        "documentNamespace": format!("https://prowess.fabwaseem.com/spdx/{}", sha256_hex(&id)),
        "creationInfo": {
            "created": time,
            "creators": [concat!("Tool: prowess-", env!("CARGO_PKG_VERSION"))],
        },
        "packages": packages,
        "relationships": relations,
    })
}

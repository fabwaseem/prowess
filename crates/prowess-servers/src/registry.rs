// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The official MCP registry, and any other that speaks its protocol v0.1.
//!
//! An entry proves that its publisher controls the GitHub account or domain in
//! its name. It says nothing about whether the server is any good, so what is
//! read here is treated as a stranger's text: only plain package names and
//! exact versions become part of a command.

use crate::value::is_variable_name;
use crate::{Link, ServerError, Value};
use prowess_source::{Http, is_loopback};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Duration;

const OFFICIAL: &str = "https://registry.modelcontextprotocol.io";
const TIMEOUT: Duration = Duration::from_secs(20);
const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// The registry refuses shorter searches.
const SHORTEST_SEARCH: usize = 3;

pub struct Registry {
    http: Http,
    base: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Deprecated,
    Deleted,
}

/// A server in the registry.
#[derive(Debug, Clone, Serialize)]
pub struct Offer {
    /// Such as `io.github.owner/server`.
    pub name: String,
    pub title: Option<String>,
    pub description: String,
    pub version: String,
    pub status: Status,
    /// Why it is deprecated.
    pub message: Option<String>,
    pub website: Option<String>,
    pub repository: Option<String>,
    /// How it can be used, the simplest first. Empty if Prowess cannot set up
    /// any of them.
    pub ways: Vec<Way>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WayKind {
    /// Runs somewhere else.
    Remote,
    Npm,
    Pypi,
    Nuget,
    Docker,
}

/// One way to use a server, with what the user still has to say.
#[derive(Debug, Clone, Serialize)]
pub struct Way {
    pub kind: WayKind,
    /// The address, or the package with its version.
    pub what: String,
    pub fields: Vec<Field>,
    #[serde(skip)]
    recipe: Recipe,
}

#[derive(Debug, Clone, Serialize)]
pub struct Field {
    pub key: String,
    pub description: String,
    pub required: bool,
    pub secret: bool,
    pub default: Option<String>,
    pub example: Option<String>,
    pub choices: Vec<String>,
    /// The environment variable to keep it in, if it is a secret.
    pub variable: String,
}

/// Text with gaps for fields.
#[derive(Debug, Clone)]
enum Part {
    Text(String),
    Field(String),
}

type Template = Vec<Part>;

/// Arguments that belong together, such as an option and its value. Left out
/// if one of the fields they need is.
#[derive(Debug, Clone, Default)]
struct Group {
    args: Vec<Template>,
    /// Fields that decide about it without being part of it.
    needs: Vec<String>,
}

#[derive(Debug, Clone)]
enum Recipe {
    Local {
        command: &'static str,
        args: Vec<Group>,
        env: Vec<(String, Template)>,
    },
    Remote {
        sse: bool,
        url: Template,
        headers: Vec<(String, Template)>,
    },
}

// What the registry sends. Unknown fields are ignored, because entries follow
// different versions of the schema.

#[derive(Deserialize)]
struct Page {
    servers: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    server: Entry,
    #[serde(rename = "_meta", default)]
    meta: Meta,
}

#[derive(Deserialize, Default)]
struct Meta {
    #[serde(rename = "io.modelcontextprotocol.registry/official")]
    official: Option<Official>,
}

#[derive(Deserialize)]
struct Official {
    #[serde(default)]
    status: String,
    #[serde(rename = "statusMessage")]
    message: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    name: String,
    title: Option<String>,
    #[serde(default)]
    description: String,
    #[serde(default)]
    version: String,
    website_url: Option<String>,
    repository: Option<Repository>,
    #[serde(default)]
    packages: Vec<Package>,
    #[serde(default)]
    remotes: Vec<Transport>,
}

#[derive(Deserialize)]
struct Repository {
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    registry_type: String,
    registry_base_url: Option<String>,
    identifier: String,
    version: Option<String>,
    transport: Transport,
    #[serde(default)]
    runtime_arguments: Vec<Input>,
    #[serde(default)]
    package_arguments: Vec<Input>,
    #[serde(default)]
    environment_variables: Vec<Input>,
}

#[derive(Deserialize)]
struct Transport {
    #[serde(rename = "type")]
    kind: String,
    url: Option<String>,
    #[serde(default)]
    headers: Vec<Input>,
    #[serde(default)]
    variables: BTreeMap<String, Input>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Input {
    name: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    value_hint: Option<String>,
    description: String,
    is_required: bool,
    is_secret: bool,
    default: Option<String>,
    placeholder: Option<String>,
    choices: Vec<String>,
    value: Option<String>,
    variables: BTreeMap<String, Input>,
}

fn matches(pattern: &'static str) -> impl Fn(&str) -> bool {
    let pattern = Regex::new(pattern).expect("a valid pattern");
    move |text| pattern.is_match(text)
}

type Check = LazyLock<Box<dyn Fn(&str) -> bool + Send + Sync>>;
/// None of these can begin with a hyphen and pass for an option.
static NPM: Check = LazyLock::new(|| {
    Box::new(matches(
        r"^(@[A-Za-z0-9_.~][\w.~-]*/)?[A-Za-z0-9_.~][\w.~-]*$",
    ))
});
static PLAIN: Check = LazyLock::new(|| Box::new(matches(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")));
static IMAGE: Check = LazyLock::new(|| {
    Box::new(matches(
        r"^[a-z0-9][\w.-]*(:\d+)?(/[a-z0-9][\w.-]*)*(:[\w][\w.-]*)?(@sha256:[0-9a-f]{64})?$",
    ))
});
static VERSION: Check = LazyLock::new(|| Box::new(matches(r"^[0-9A-Za-z][0-9A-Za-z.+_!-]*$")));
static HEADER: Check = LazyLock::new(|| Box::new(matches(r"^[A-Za-z0-9!#$%&'*+.^_`|~-]+$")));
static NAME: Check = LazyLock::new(|| Box::new(matches(r"^[a-zA-Z0-9.-]+/[a-zA-Z0-9._-]+$")));

impl Default for Registry {
    fn default() -> Self {
        Self::at(OFFICIAL)
    }
}

impl Registry {
    /// Another registry with the same protocol.
    pub fn at(base: &str) -> Self {
        let local = base.strip_prefix("http://").is_some_and(is_loopback);
        Self {
            http: Http::new(local, TIMEOUT),
            base: base.trim_end_matches('/').into(),
        }
    }

    pub fn address(&self) -> &str {
        &self.base
    }

    /// Servers with `words` in their name, the newest version of each. The
    /// registry only searches names, and reads the words as one.
    pub fn search(&self, words: &str, limit: usize) -> Result<Vec<Offer>, ServerError> {
        let words = words.trim();
        if words.chars().count() < SHORTEST_SEARCH {
            let reason = format!("a search needs at least {SHORTEST_SEARCH} letters");
            return Err(ServerError::Registry(reason));
        }
        let (words, limit) = (encode(words), limit.clamp(1, 100));
        let path = format!("servers?version=latest&limit={limit}&search={words}");
        let page: Page = self.get(&path)?;
        let mut offers: Vec<Offer> = page.servers.into_iter().map(Offer::from).collect();
        offers.retain(|offer| offer.status != Status::Deleted);
        // Those that can be used come first. Otherwise as the registry has it.
        offers.sort_by_key(|offer| (offer.status != Status::Active, offer.ways.is_empty()));
        Ok(offers)
    }

    /// One server, in its newest version unless told otherwise.
    pub fn server(&self, name: &str, version: Option<&str>) -> Result<Offer, ServerError> {
        if !NAME(name) || version.is_some_and(|version| !VERSION(version)) {
            return Err(ServerError::NotFound(name.escape_debug().to_string()));
        }
        let version = encode(version.unwrap_or("latest"));
        let path = format!("servers/{}/versions/{version}", encode(name));
        let row: Row = self.get(&path).map_err(|error| match error {
            ServerError::Registry(text) if text.ends_with("404") => {
                ServerError::NotFound(name.into())
            }
            error => error,
        })?;
        let offer = Offer::from(row);
        if offer.name != name {
            let reason = format!("asked for {name}, got `{}`", offer.name.escape_debug());
            return Err(ServerError::Registry(reason));
        }
        Ok(offer)
    }

    fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, ServerError> {
        let url = format!("{}/v0.1/{path}", self.base);
        let bytes = self.http.get(&url, MAX_BYTES);
        let bytes = bytes.map_err(ServerError::Registry)?;
        serde_json::from_slice(&bytes)
            .map_err(|error| ServerError::Registry(format!("its answer cannot be read: {error}")))
    }
}

fn encode(text: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~".contains(&b);
    text.bytes()
        .map(|b| {
            if plain(b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// `server` in `io.github.owner/server`.
/// What to call a server of the registry. Many are only called `mcp`, which
/// says nothing next to others, so those get the name of their publisher.
pub fn short_name(name: &str) -> &str {
    let (publisher, short) = name.split_once('/').unwrap_or(("", name));
    if !says_nothing(short) {
        return short;
    }
    let mut parts = publisher.rsplit('.');
    parts
        .find(|part| !part.is_empty() && !says_nothing(part))
        .unwrap_or(short)
}

fn says_nothing(name: &str) -> bool {
    ["mcp", "server", "mcp-server", "mcp_server", "mcpserver"]
        .iter()
        .any(|word| name.eq_ignore_ascii_case(word))
}

impl Offer {
    /// What to call it in an agent's file.
    pub fn short_name(&self) -> &str {
        short_name(&self.name)
    }
}

impl From<Row> for Offer {
    fn from(row: Row) -> Self {
        let Row { server, meta } = row;
        let official = meta.official;
        let status = match official.as_ref().map(|meta| meta.status.as_str()) {
            Some("deprecated") => Status::Deprecated,
            Some("deleted") => Status::Deleted,
            _ => Status::Active,
        };
        let remotes = server
            .remotes
            .iter()
            .filter_map(|it| remote(&server.name, it));
        let mut ways: Vec<Way> = remotes
            .chain(
                server
                    .packages
                    .iter()
                    .filter_map(|it| package(&server.name, it)),
            )
            .collect();
        ways.sort_by_key(|way| way.kind);
        let web = |url: Option<String>| url.filter(|url| url.starts_with("https://"));
        Self {
            name: server.name,
            title: server.title,
            description: server.description,
            version: server.version,
            status,
            message: official.and_then(|meta| meta.message),
            website: web(server.website_url),
            repository: web(server.repository.and_then(|repository| repository.url)),
            ways,
        }
    }
}

/// Collects what has to be asked while templates are made.
struct Asked<'a> {
    fields: Vec<Field>,
    /// Of the server, for variables with a name of their own.
    name: &'a str,
}

impl<'a> Asked<'a> {
    fn new(name: &'a str) -> Self {
        Self {
            fields: Vec::new(),
            name,
        }
    }

    /// `API_KEY` is a good name already. `Authorization` is not.
    fn variable(&self, key: &str) -> String {
        if is_variable_name(key) && !key.contains(char::is_lowercase) {
            return key.into();
        }
        let plain = |c: char| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        };
        let name = format!("{}_{key}", short_name(self.name))
            .chars()
            .map(plain)
            .collect::<String>();
        if is_variable_name(&name) {
            name
        } else {
            format!("MCP_{name}")
        }
    }

    /// The text of an input. `key` is what the user is asked for if the whole
    /// of it is open.
    fn template(&mut self, key: &str, input: &Input) -> Template {
        let Some(value) = &input.value else {
            self.ask(key, input);
            return vec![Part::Field(key.into())];
        };
        self.fill(value, &input.variables, input)
    }

    /// Splits `text {gap} text`. What is said about the gaps is in
    /// `variables`, or else in `about`.
    fn fill(&mut self, text: &str, variables: &BTreeMap<String, Input>, about: &Input) -> Template {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some((before, name, after)) = gap(rest) {
            if !before.is_empty() {
                parts.push(Part::Text(before.into()));
            }
            match variables.get(name) {
                Some(Input {
                    value: Some(fixed), ..
                }) => parts.push(Part::Text(fixed.clone())),
                known => {
                    self.ask(name, known.unwrap_or(about));
                    parts.push(Part::Field(name.into()));
                }
            }
            rest = after;
        }
        if !rest.is_empty() || parts.is_empty() {
            parts.push(Part::Text(rest.into()));
        }
        parts
    }

    fn ask(&mut self, key: &str, input: &Input) {
        if self.fields.iter().any(|field| field.key == key) {
            return;
        }
        self.fields.push(Field {
            key: key.into(),
            description: input.description.clone(),
            required: input.is_required,
            secret: input.is_secret,
            default: input.default.clone().filter(|text| !text.is_empty()),
            example: input.placeholder.clone().filter(|text| !text.is_empty()),
            choices: input.choices.clone(),
            variable: self.variable(key),
        });
    }

    fn argument(&mut self, input: &Input) -> Option<Group> {
        let group = |args| {
            Some(Group {
                args,
                needs: Vec::new(),
            })
        };
        let named = input.kind.as_deref() == Some("named");
        let hint = input.value_hint.as_deref().unwrap_or("argument");
        let name = input.name.as_deref().filter(|name| !name.is_empty());
        if !named {
            return group(vec![self.template(name.unwrap_or(hint), input)]);
        }
        let name = name?;
        let option = vec![Part::Text(name.into())];
        // An option without a value, such as `--verbose`.
        let bare = input.value.is_none() && input.description.is_empty() && !input.is_required;
        if bare {
            return group(vec![option]);
        }
        let key = name.trim_start_matches('-');
        group(vec![option, self.template(key, input)])
    }
}

/// The text before the first `{name}`, the name, and the text after it.
fn gap(text: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = text.split_once('{')?;
    let (name, after) = rest.split_once('}')?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    (!name.is_empty() && name.bytes().all(plain)).then_some((before, name, after))
}

fn remote(name: &str, transport: &Transport) -> Option<Way> {
    let sse = match transport.kind.as_str() {
        "streamable-http" => false,
        "sse" => true,
        _ => return None,
    };
    let url = transport.url.as_deref()?;
    // The host has to be known before the user fills anything in.
    let host = url.strip_prefix("https://")?.split('/').next()?;
    if host.is_empty() || host.contains(['@', '\\']) || url.contains(char::is_whitespace) {
        return None;
    }
    let mut asked = Asked::new(name);
    let recipe = Recipe::Remote {
        sse,
        url: asked.fill(
            url,
            &transport.variables,
            &Input {
                is_required: true,
                ..Input::default()
            },
        ),
        headers: named(&mut asked, &transport.headers, &**HEADER)?,
    };
    Some(Way {
        kind: WayKind::Remote,
        what: url.into(),
        fields: asked.fields,
        recipe,
    })
}

/// Variables or headers. Gives up on names that could mean something else.
fn named(
    asked: &mut Asked,
    inputs: &[Input],
    usable: &dyn Fn(&str) -> bool,
) -> Option<Vec<(String, Template)>> {
    inputs
        .iter()
        .map(|input| {
            let name = input.name.clone().filter(|name| usable(name))?;
            let template = asked.template(&name, input);
            Some((name, template))
        })
        .collect()
}

fn package(name: &str, package: &Package) -> Option<Way> {
    // A package that opens a port has to be started by the user.
    if package.transport.kind != "stdio" {
        return None;
    }
    let id = package.identifier.as_str();
    let version = package.version.as_deref().filter(|text| !text.is_empty());
    if version.is_some_and(|version| !VERSION(version) || version == "latest") {
        return None;
    }
    let base = package.registry_base_url.as_deref();
    let from = |usual: &str| base.is_none_or(|url| url.trim_end_matches('/') == usual);
    let with = |sign: &str| {
        format!(
            "{id}{}",
            version.map_or(String::new(), |v| format!("{sign}{v}"))
        )
    };
    let (kind, command, what, usable) = match package.registry_type.as_str() {
        "npm" => {
            let usable = NPM(id) && from("https://registry.npmjs.org");
            (WayKind::Npm, "npx", with("@"), usable)
        }
        "pypi" => {
            let usable = PLAIN(id) && from("https://pypi.org");
            (WayKind::Pypi, "uvx", with("=="), usable)
        }
        "nuget" => {
            let usable = PLAIN(id) && from("https://api.nuget.org/v3/index.json");
            (WayKind::Nuget, "dnx", with("@"), usable)
        }
        "oci" => {
            let tagged = id
                .rsplit('/')
                .next()
                .is_some_and(|end| end.contains([':', '@']));
            let what = if tagged { id.into() } else { with(":") };
            (WayKind::Docker, "docker", what, IMAGE(id))
        }
        _ => return None,
    };
    if !usable {
        return None;
    }
    let mut asked = Asked::new(name);
    let env = named(
        &mut asked,
        &package.environment_variables,
        &is_variable_name,
    )?;
    let fixed = |text: &str| Group {
        args: vec![vec![Part::Text(text.into())]],
        needs: Vec::new(),
    };
    let has = |option: &str| {
        let mut inputs = package.runtime_arguments.iter();
        inputs.any(|input| [&input.name, &input.value].contains(&&Some(option.to_string())))
    };
    let mut args = Vec::new();
    match kind {
        // Otherwise it would wait for an answer nobody sees.
        WayKind::Npm if !has("-y") && !has("--yes") => args.push(fixed("-y")),
        WayKind::Docker => {
            for option in ["run", "-i", "--rm"] {
                if !has(option) {
                    args.push(fixed(option));
                }
            }
        }
        _ => {}
    }
    for input in &package.runtime_arguments {
        args.push(asked.argument(input)?);
    }
    if kind == WayKind::Docker {
        // The container only sees the variables that are handed on.
        for (name, template) in &env {
            let text = |text: &str| vec![Part::Text(text.into())];
            args.push(Group {
                args: vec![text("-e"), text(name)],
                needs: fields(template).map(String::from).collect(),
            });
        }
    }
    // `uvx --from package command` already names it.
    if !(kind == WayKind::Pypi && has("--from")) {
        args.push(fixed(&what));
    }
    if kind == WayKind::Nuget {
        args.push(fixed("--yes"));
        if !package.package_arguments.is_empty() {
            args.push(fixed("--"));
        }
    }
    for input in &package.package_arguments {
        args.push(asked.argument(input)?);
    }
    Some(Way {
        kind,
        what,
        fields: asked.fields,
        recipe: Recipe::Local { command, args, env },
    })
}

fn fields(template: &Template) -> impl Iterator<Item = &str> {
    template.iter().filter_map(|part| match part {
        Part::Field(key) => Some(key.as_str()),
        Part::Text(_) => None,
    })
}

/// `None` if a field has no answer.
fn render(template: &Template, answers: &BTreeMap<&str, &str>) -> Option<String> {
    template
        .iter()
        .map(|part| match part {
            Part::Text(text) => Some(text.as_str()),
            Part::Field(key) => answers.get(key.as_str()).copied(),
        })
        .collect()
}

impl Way {
    /// Whether the package always is the one that the entry describes. Not
    /// known for something that runs elsewhere.
    pub fn is_pinned(&self) -> bool {
        match self.kind {
            WayKind::Remote => false,
            WayKind::Npm | WayKind::Nuget => self.what.rfind('@').is_some_and(|at| at > 0),
            WayKind::Pypi => self.what.contains("=="),
            WayKind::Docker => self.what.contains("@sha256:"),
        }
    }

    /// Needed keys without an answer are read from the environment.
    pub fn keys_from_environment(&self, answers: &mut BTreeMap<String, String>) {
        for field in &self.fields {
            let open = answers.get(&field.key).is_none_or(String::is_empty);
            if open && field.required && field.secret && field.default.is_none() {
                let variable = Value::variable(&field.variable);
                answers.insert(field.key.clone(), variable.expose().into());
            }
        }
    }

    /// Puts the answers in. What was left empty is left out, and an answer
    /// may be `${NAME}` for a variable of the environment.
    pub fn fill(&self, answers: &BTreeMap<String, String>) -> Result<Link, ServerError> {
        let mut known = BTreeMap::new();
        for field in &self.fields {
            let given = answers.get(&field.key).filter(|text| !text.is_empty());
            match given.or(field.default.as_ref()) {
                Some(answer) => {
                    let open = !crate::value::references(answer).is_empty();
                    if !field.choices.is_empty() && !open && !field.choices.contains(answer) {
                        return Err(ServerError::NotAChoice {
                            key: field.key.clone(),
                            choices: field.choices.clone(),
                        });
                    }
                    known.insert(field.key.as_str(), answer.as_str());
                }
                None if field.required => return Err(ServerError::Missing(field.key.clone())),
                None => {}
            }
        }
        let values = |named: &[(String, Template)]| -> BTreeMap<String, Value> {
            let filled = |(name, template): &(String, Template)| {
                Some((name.clone(), Value::new(render(template, &known)?)))
            };
            named.iter().filter_map(filled).collect()
        };
        Ok(match &self.recipe {
            Recipe::Local { command, args, env } => Link::Local {
                command: (*command).into(),
                args: args
                    .iter()
                    .filter(|group| {
                        group
                            .needs
                            .iter()
                            .all(|key| known.contains_key(key.as_str()))
                    })
                    .filter_map(|group| {
                        let args = group.args.iter().map(|arg| render(arg, &known));
                        args.collect::<Option<Vec<String>>>()
                    })
                    .flatten()
                    .collect(),
                env: values(env),
                cwd: None,
            },
            Recipe::Remote { sse, url, headers } => {
                let url = render(url, &known);
                // Fields in the address are always required, unless the entry
                // says otherwise and then makes no sense without them.
                let url = url.ok_or_else(|| ServerError::Missing(self.what.clone()))?;
                let headers = values(headers);
                if *sse {
                    Link::Sse { url, headers }
                } else {
                    Link::Http { url, headers }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(server: &str) -> Offer {
        let row = format!(r#"{{"server":{{"name":"io.github.a/b","version":"1.0.0",{server}}}}}"#);
        Offer::from(serde_json::from_str::<Row>(&row).expect("a row"))
    }

    fn answers(given: &[(&str, &str)]) -> BTreeMap<String, String> {
        let own = |(key, value): &(&str, &str)| ((*key).into(), (*value).into());
        given.iter().map(own).collect()
    }

    fn local(link: Link) -> (String, BTreeMap<String, Value>) {
        match link {
            Link::Local {
                command, args, env, ..
            } => (format!("{command} {}", args.join(" ")), env),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_npm_package_is_pinned_and_asks_for_its_keys() {
        let offer = offer(
            r#""packages":[{"registryType":"npm","identifier":"@a/server","version":"1.2.3","transport":{"type":"stdio"},
            "packageArguments":[{"type":"positional","value":"serve"},{"type":"named","name":"--root","description":"Folder"}],
            "environmentVariables":[{"name":"TOKEN","isRequired":true,"isSecret":true},{"name":"MODE","choices":["a","b"]}]}]"#,
        );
        let way = &offer.ways[0];
        assert!(way.is_pinned() && way.fields.iter().any(|field| field.secret));
        assert!(
            matches!(way.fill(&answers(&[])), Err(ServerError::Missing(key)) if key == "TOKEN")
        );
        let wrong = way.fill(&answers(&[("TOKEN", "x"), ("MODE", "c")]));
        assert!(matches!(wrong, Err(ServerError::NotAChoice { .. })));
        let (command, env) = local(
            way.fill(&answers(&[("TOKEN", "${TOKEN}")]))
                .expect("complete"),
        );
        assert_eq!(command, "npx -y @a/server@1.2.3 serve");
        assert_eq!(env.keys().collect::<Vec<_>>(), ["TOKEN"]);
        let all = answers(&[("TOKEN", "x"), ("root", "C:/my files")]);
        let (command, _) = local(way.fill(&all).expect("complete"));
        assert!(command.ends_with("serve --root C:/my files"));
    }

    #[test]
    fn a_name_says_something() {
        assert_eq!(short_name("io.github.a/notes"), "notes");
        assert_eq!(short_name("ai.cloudbrowser/mcp"), "cloudbrowser");
        assert_eq!(short_name("com.acme.mcp/Server"), "acme");
        assert_eq!(short_name("mcp"), "mcp");
    }

    #[test]
    fn suggests_variables_for_keys() {
        let named = |key: &str| Asked::new("io.github.a/my-server").variable(key);
        assert_eq!(named("API_KEY"), "API_KEY");
        assert_eq!(named("Authorization"), "MY_SERVER_AUTHORIZATION");
        assert_eq!(Asked::new("a/1x").variable("k"), "MCP_1X_K");
    }

    #[test]
    fn docker_and_uvx_follow_their_own_rules() {
        let docker = offer(
            r#""packages":[{"registryType":"oci","identifier":"ghcr.io/a/b:1.0","transport":{"type":"stdio"},
            "environmentVariables":[{"name":"KEY","isSecret":true}]}]"#,
        );
        let (command, _) = local(
            docker.ways[0]
                .fill(&answers(&[]))
                .expect("nothing is required"),
        );
        assert_eq!(command, "docker run -i --rm ghcr.io/a/b:1.0");
        let (command, _) = local(
            docker.ways[0]
                .fill(&answers(&[("KEY", "s")]))
                .expect("complete"),
        );
        assert_eq!(command, "docker run -i --rm -e KEY ghcr.io/a/b:1.0");
        assert!(!docker.ways[0].is_pinned());
        let from = offer(
            r#""packages":[{"registryType":"pypi","identifier":"scan","version":"0.4.1","transport":{"type":"stdio"},
            "runtimeArguments":[{"type":"named","name":"--from","value":"scan[mcp]==0.4.1"},{"type":"positional","value":"scan-mcp"}]}]"#,
        );
        let (command, _) = local(from.ways[0].fill(&answers(&[])).expect("complete"));
        assert_eq!(command, "uvx --from scan[mcp]==0.4.1 scan-mcp");
    }

    #[test]
    fn a_website_gets_its_header_and_address_filled() {
        let offer = offer(
            r#""remotes":[{"type":"streamable-http","url":"https://x.invalid/{team}/mcp","variables":{"team":{"isRequired":true}},
            "headers":[{"name":"Authorization","value":"Bearer {key}","isSecret":true}]}]"#,
        );
        let link = offer.ways[0].fill(&answers(&[("team", "t"), ("key", "${KEY}")]));
        let Ok(Link::Http { url, headers }) = link else {
            panic!("{link:?}")
        };
        assert_eq!(url, "https://x.invalid/t/mcp");
        assert_eq!(headers["Authorization"].expose(), "Bearer ${KEY}");
        let without = offer.ways[0].fill(&answers(&[("team", "t")]));
        assert!(matches!(without, Ok(Link::Http { headers, .. }) if headers.is_empty()));
    }

    #[test]
    fn nothing_strange_becomes_part_of_a_command() {
        let package = |kind: &str, id: &str, more: &str| {
            let text = format!(
                r#""packages":[{{"registryType":"{kind}","identifier":"{id}","transport":{{"type":"stdio"}}{more}}}]"#
            );
            offer(&text).ways.len()
        };
        assert_eq!(package("npm", "good", ""), 1);
        for (kind, id, more) in [
            ("npm", "--registry=https://x.invalid", ""),
            ("npm", "https://x.invalid/a.tgz", ""),
            ("npm", "a b", ""),
            ("npm", "good", r#","version":"1 --x""#),
            ("npm", "good", r#","version":"latest""#),
            ("npm", "good", r#","registryBaseUrl":"https://x.invalid""#),
            ("npm", "good", r#","environmentVariables":[{"name":"A=B"}]"#),
            ("pypi", "git+https://x.invalid", ""),
            ("oci", "-v/:/host", ""),
            ("mcpb", "https://x.invalid/a.mcpb", ""),
        ] {
            assert_eq!(package(kind, id, more), 0, "{kind} {id} {more}");
        }
        for url in [
            "http://x.invalid/mcp",
            "https://{host}@x.invalid",
            "https://",
        ] {
            let text = format!(r#""remotes":[{{"type":"sse","url":"{url}"}}]"#);
            assert!(offer(&text).ways.is_empty(), "{url}");
        }
    }
}

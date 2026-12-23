// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Every MCP server there is, to look for one. What a server needs is asked of
//! the registry when somebody chooses it.

use crate::desk::{Answer, Desk, say};
use crate::look::visible;
use crate::servers::ServerOffer;
use crate::topics::{group_of, tally};
use prowess_engine::{Grain, ListedServer, ServerListing, momentum};
use prowess_servers::short_name;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::sync::Arc;
use std::time::{Duration, Instant};
use ts_rs::TS;

const PART: usize = 60;
/// The engine decides whether there is a newer list.
const FRESH: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ServerOrder {
    #[default]
    Stars,
    Trending,
    Newest,
    Name,
    Publisher,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerQuery {
    pub words: String,
    pub group: Option<String>,
    pub order: ServerOrder,
    /// Only from publishers that GitHub has checked.
    pub verified: bool,
    /// Only those that work without a key.
    pub keyless: bool,
    /// Only those that run elsewhere, so that nothing starts here.
    pub remote: bool,
    /// How many of them are shown already.
    pub from: usize,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerShelf {
    /// The day the list was made.
    pub made: String,
    pub all: usize,
    pub fitting: usize,
    /// How many would fit in each group, and in all groups together.
    pub groups: Vec<(String, usize)>,
    pub in_all_groups: usize,
    /// False until `whole_server_list` has fetched the newest list.
    pub whole: bool,
    /// It is known how much some have grown.
    pub trending: bool,
    pub servers: Vec<ServerCard>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerCard {
    /// As the registry has it.
    pub name: String,
    /// For people.
    pub title: String,
    pub short_name: String,
    pub publisher: String,
    pub description: String,
    /// It can run on this computer, and somewhere else.
    pub local: bool,
    pub remote: bool,
    pub key: bool,
    pub updated: String,
    #[ts(type = "number | null")]
    pub stars: Option<u64>,
    /// New stars of the last week counted, if that is known.
    #[ts(type = "number | null")]
    pub week: Option<u64>,
    pub verified: bool,
    /// `owner/name` on GitHub.
    pub repository: Option<String>,
}

struct Item {
    server: ListedServer,
    group: &'static str,
    name: String,
    text: String,
}

impl Item {
    fn momentum(&self) -> Option<u64> {
        momentum(self.server.week, self.server.stars, Grain::Stars)
    }

    fn publisher(&self) -> &str {
        let name = &self.server.name;
        name.split_once('/')
            .map_or(name, |(publisher, _)| publisher)
    }
}

pub(crate) struct ServerShelves {
    made: String,
    whole: bool,
    since: Instant,
    items: Vec<Item>,
}

impl From<&Item> for ServerCard {
    fn from(item: &Item) -> Self {
        let server = &item.server;
        let name = short_name(&server.name);
        Self {
            name: server.name.clone(),
            title: visible(server.title.as_deref().unwrap_or(name)),
            short_name: name.into(),
            publisher: item.publisher().into(),
            description: visible(&server.description),
            local: server.runs.iter().any(|way| way != "remote"),
            remote: server.runs.iter().any(|way| way == "remote"),
            key: server.key,
            updated: server.updated.clone(),
            stars: server.stars,
            week: server.week,
            verified: server.verified,
            repository: server.repository.clone(),
        }
    }
}

impl ServerShelves {
    /// Where the source of a server is. Only ever a repository on GitHub.
    fn page(&self, name: &str) -> Option<String> {
        let mut servers = self.items.iter().map(|item| &item.server);
        let server = servers.find(|server| server.name == name)?;
        let (owner, repository) = server.repository.as_deref()?.split_once('/')?;
        let plain = |part: &str| {
            let sign = |letter: char| letter.is_ascii_alphanumeric() || "-_.".contains(letter);
            part.chars().all(sign) && part.chars().any(|letter| letter != '.')
        };
        (plain(owner) && plain(repository))
            .then(|| format!("https://github.com/{owner}/{repository}"))
    }

    fn new(list: ServerListing, whole: bool) -> Self {
        let item = |server: ListedServer| {
            let title = server.title.as_deref().unwrap_or_default();
            let name = format!("{} {title}", short_name(&server.name)).to_lowercase();
            Item {
                group: group_of(&name, &server.description.to_lowercase()),
                text: server.text(),
                name,
                server,
            }
        };
        Self {
            made: list.made,
            whole,
            since: Instant::now(),
            items: list.servers.into_iter().map(item).collect(),
        }
    }

    fn find(&self, query: &ServerQuery) -> ServerShelf {
        let words = query.words.trim().to_lowercase();
        let parts: Vec<&str> = words.split_whitespace().collect();
        let fits = |item: &&Item| {
            (!query.verified || item.server.verified)
                && (!query.keyless || !item.server.key)
                && (!query.remote || item.server.runs.iter().any(|way| way == "remote"))
                && (query.order != ServerOrder::Trending || item.momentum().is_some())
                && parts.iter().all(|part| item.text.contains(part))
        };
        let mut found: Vec<&Item> = self.items.iter().filter(fits).collect();
        let in_all_groups = found.len();
        let groups = tally(found.iter().map(|item| item.group));
        if let Some(group) = &query.group {
            found.retain(|item| item.group == group);
        }
        // The list has those with the most stars first, and sorting keeps the
        // order of equals.
        match query.order {
            ServerOrder::Stars => {}
            ServerOrder::Trending => found.sort_by_key(|item| Reverse(item.momentum())),
            ServerOrder::Newest => found.sort_by_key(|item| Reverse(&item.server.updated)),
            ServerOrder::Name => found.sort_by_key(|item| &item.name),
            ServerOrder::Publisher => found.sort_by_key(|item| item.publisher()),
        }
        if !parts.is_empty() {
            found.sort_by_key(|item| {
                let named = parts.iter().all(|part| item.name.contains(part));
                (!named, !(named && item.server.verified))
            });
        }
        let part = found.iter().skip(query.from).take(PART);
        ServerShelf {
            made: self.made.clone(),
            whole: self.whole,
            trending: self.items.iter().any(|item| item.server.week.is_some()),
            all: self.items.len(),
            fitting: found.len(),
            groups,
            in_all_groups,
            servers: part.map(|item| ServerCard::from(*item)).collect(),
        }
    }
}

impl Desk {
    fn server_shelves(&self) -> Answer<Arc<ServerShelves>> {
        let known = self.state().server_shelves.clone();
        if let Some(known) = known {
            return Ok(known);
        }
        let list = self.engine.listed_servers_at_once().map_err(say)?;
        let shelves = Arc::new(ServerShelves::new(list, false));
        // The whole list may have come meanwhile.
        let mut state = self.state();
        Ok(state.server_shelves.get_or_insert(shelves).clone())
    }

    /// Fetches the newest list with every server, which can take a minute.
    pub fn whole_server_list(&self) -> Answer<()> {
        let _one_at_a_time = self
            .fetching_servers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let known = self.state().server_shelves.clone();
        if known.is_some_and(|known| known.whole && known.since.elapsed() < FRESH) {
            return Ok(());
        }
        let list = self.engine.listed_servers().map_err(say)?;
        self.state().server_shelves = Some(Arc::new(ServerShelves::new(list, true)));
        Ok(())
    }

    pub fn discover_servers(&self, query: &ServerQuery) -> Answer<ServerShelf> {
        Ok(self.server_shelves()?.find(query))
    }

    /// The page of a server's source. The window names a server, not an
    /// address.
    pub fn server_page(&self, name: &str) -> Answer<String> {
        self.server_shelves()?
            .page(name)
            .ok_or_else(|| "this server does not say where its source is".into())
    }

    /// What it takes to use a server of the registry, in its newest version.
    pub fn look_at_server(&self, name: &str) -> Answer<ServerOffer> {
        let offer = self.engine.registry().server(name, None).map_err(say)?;
        let shown = ServerOffer::from(&offer);
        self.state().offers = vec![offer];
        Ok(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(name: &str, description: &str, more: ListedServer) -> ListedServer {
        ListedServer {
            name: name.into(),
            description: description.into(),
            ..more
        }
    }

    fn shelves() -> ServerShelves {
        let remote = || ListedServer {
            runs: vec!["remote".into()],
            key: true,
            verified: true,
            stars: Some(9),
            updated: "2026-01-01".into(),
            ..ListedServer::default()
        };
        let local = |updated: &str| ListedServer {
            runs: vec!["npm".into()],
            updated: updated.into(),
            ..ListedServer::default()
        };
        let servers = [
            server("com.x/tracker", "Issues, and a postgres", remote()),
            server("io.github.b/postgres", "A database", local("2026-03-01")),
            server("io.github.a/zoo", "Animals", local("2026-02-01")),
        ];
        let list = serde_json::json!({ "version": 1, "made": "2026-12-23", "servers": servers });
        ServerShelves::new(serde_json::from_value(list).unwrap(), true)
    }

    fn names(query: &ServerQuery) -> Vec<String> {
        let found = shelves().find(query).servers.into_iter();
        found.map(|server| server.short_name).collect()
    }

    #[test]
    fn servers_are_filtered_and_sorted() {
        let all = ServerQuery::default;
        assert_eq!(names(&all()), ["tracker", "postgres", "zoo"]);
        let order = |order| ServerQuery { order, ..all() };
        assert_eq!(
            names(&order(ServerOrder::Newest)),
            ["postgres", "zoo", "tracker"]
        );
        assert_eq!(
            names(&order(ServerOrder::Publisher)),
            ["tracker", "zoo", "postgres"]
        );
        let keyless = ServerQuery {
            keyless: true,
            ..all()
        };
        assert_eq!(names(&keyless), ["postgres", "zoo"]);
        let remote = ServerQuery {
            remote: true,
            verified: true,
            ..all()
        };
        assert_eq!(names(&remote), ["tracker"]);
        // Its name counts more than its stars.
        let words = ServerQuery {
            words: "Postgres".into(),
            ..all()
        };
        assert_eq!(names(&words), ["postgres", "tracker"]);
        let found = shelves().find(&words);
        assert_eq!((found.all, found.in_all_groups), (3, 2));
        let data = ServerQuery {
            group: Some("Data".into()),
            ..all()
        };
        assert!(names(&data).contains(&"postgres".into()));
    }

    #[test]
    fn a_page_is_always_a_repository_on_github() {
        let page = |repository: &str| {
            let one = ListedServer {
                repository: Some(repository.into()),
                ..ListedServer::default()
            };
            let servers = [server("com.x/tracker", "", one)];
            let list = serde_json::json!({ "version": 1, "made": "", "servers": servers });
            let shelves = ServerShelves::new(serde_json::from_value(list).unwrap(), true);
            shelves.page("com.x/tracker")
        };
        let good = page("x/tracker.js").unwrap();
        assert_eq!(good, "https://github.com/x/tracker.js");
        for bad in ["x", "x/..", "x/y/z", "x/y?z", "@evil.example/y"] {
            assert_eq!(page(bad), None, "{bad}");
        }
        assert_eq!(shelves().page("com.x/tracker"), None);
    }
}

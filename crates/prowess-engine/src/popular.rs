//! Every skill that skills.sh has counted: a list that the project makes once a
//! day (see `scripts/catalogue`). It is one file, the same for everybody, so
//! asking for it says nothing about the person who asks, nor does a search.

use crate::context::Engine;
use crate::error::EngineError;
use crate::fsx::write_atomic;
use prowess_source::Http;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const ADDRESS: &str = "https://raw.githubusercontent.com/fabwaseem/prowess/catalogue/skills.json";
const VERSION: u32 = 2;
const LARGEST: u64 = 64 * 1024 * 1024;
const FRESH: Duration = Duration::from_secs(20 * 60 * 60);
const WAIT: Duration = Duration::from_secs(90);

/// The most installed first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popular {
    /// The day it was made, such as 2026-12-23.
    pub made: String,
    pub skills: Vec<PopularSkill>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PopularSkill {
    pub name: String,
    pub description: String,
    pub source: String,
    pub path: String,
    /// As counted by skills.sh, for everybody who uses its command.
    pub installs: u64,
    /// skills.sh knows the publisher as the maker of the product.
    pub official: bool,
    /// The worst thing that `audit` found when the list was made.
    pub danger: Option<String>,
}

/// The file. What the skills of one repository share is there only once.
#[derive(Deserialize)]
struct Listed {
    version: u32,
    made: String,
    repositories: Vec<Repository>,
}

#[derive(Deserialize)]
struct Repository {
    /// `owner/name` on GitHub, or the identifier of another source.
    source: String,
    official: bool,
    skills: Vec<ListedSkill>,
}

#[derive(Deserialize)]
struct ListedSkill {
    name: String,
    description: String,
    path: String,
    installs: u64,
    danger: Option<String>,
}

fn understand(text: &[u8]) -> Result<Popular, String> {
    let list: Listed = serde_json::from_slice(text).map_err(|error| error.to_string())?;
    if list.version != VERSION {
        return Err("this version of Prowess is too old for it".into());
    }
    let mut skills = Vec::new();
    for repository in list.repositories {
        let source = if repository.source.contains(':') {
            repository.source
        } else {
            format!("github:{}", repository.source)
        };
        skills.extend(repository.skills.into_iter().map(|skill| PopularSkill {
            name: skill.name,
            description: skill.description,
            source: source.clone(),
            path: skill.path,
            installs: skill.installs,
            official: repository.official,
            danger: skill.danger,
        }));
    }
    skills.sort_by(|a, b| {
        let same = || (&a.name, &a.source, &a.path).cmp(&(&b.name, &b.source, &b.path));
        b.installs.cmp(&a.installs).then_with(same)
    });
    Ok(Popular {
        made: list.made,
        skills,
    })
}

impl Engine {
    fn popular_path(&self) -> PathBuf {
        self.cache_path().join("skills.json")
    }

    /// The list from today, or an older copy if there is no connection.
    pub fn popular(&self) -> Result<Popular, EngineError> {
        let path = self.popular_path();
        let known = fs::read(&path).ok().and_then(|text| understand(&text).ok());
        let age = fs::metadata(&path).and_then(|meta| meta.modified());
        let is_fresh = age.is_ok_and(|time| time.elapsed().is_ok_and(|age| age < FRESH));
        if let Some(known) = known.clone().filter(|_| is_fresh) {
            return Ok(known);
        }
        let address = self.catalogue.as_deref().unwrap_or(ADDRESS);
        let http = Http::new(address.starts_with("http://127.0.0.1:"), WAIT);
        let found = http
            .get(address, LARGEST)
            .and_then(|text| understand(&text).map(|list| (text, list)));
        match (found, known) {
            (Ok((text, list)), _) => {
                // Without the copy it is only fetched again.
                if fs::create_dir_all(self.cache_path()).is_ok() {
                    drop(write_atomic(&path, &text));
                }
                Ok(list)
            }
            (Err(_), Some(known)) => Ok(known),
            (Err(error), None) => Err(EngineError::Popular(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;
    use std::io::{Read, Write};

    const LIST: &str = r#"{"version":2,"made":"2026-12-23","installsFrom":"skills.sh","repositories":[
        {"source":"o/r","checked":"2026-12-23","failed":0,"official":true,"skills":[
            {"name":"a","description":"A.","path":"skills/a","installs":5,"danger":null},
            {"name":"b","description":"B.","path":"skills/b","installs":2,"danger":"high"}]},
        {"source":"git:https://x.example/r","official":false,"skills":[
            {"name":"c","description":"C.","path":"","installs":3,"danger":null}]}]}"#;

    #[test]
    fn the_most_installed_come_first() {
        let list = understand(LIST.as_bytes()).unwrap();
        let shown: Vec<_> = list
            .skills
            .iter()
            .map(|skill| (skill.name.as_str(), skill.source.as_str(), skill.official))
            .collect();
        assert_eq!(
            shown,
            [
                ("a", "github:o/r", true),
                ("c", "git:https://x.example/r", false),
                ("b", "github:o/r", true)
            ]
        );
    }

    #[test]
    fn a_copy_is_kept_for_when_there_is_no_connection() {
        let dir = tempfile::tempdir().unwrap();
        let mut engine = Engine::new(dir.path().join("state"), Environment::default());
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        engine.catalogue = Some(format!("http://{}/list", server.local_addr().unwrap()));
        let answer = std::thread::spawn(move || {
            let mut stream = server.accept().unwrap().0;
            let mut asked = [0; 1024];
            let length = stream.read(&mut asked).unwrap();
            let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", LIST.len());
            stream.write_all((head + LIST).as_bytes()).unwrap();
            String::from_utf8_lossy(&asked[..length]).to_lowercase()
        });
        assert_eq!(engine.popular().unwrap().skills[0].installs, 5);
        assert!(!answer.join().unwrap().contains("cookie"));

        // Nobody answers any more.
        assert!(engine.popular().is_ok());
        let file = fs::File::options().write(true).open(engine.popular_path());
        file.unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        assert_eq!(engine.popular().unwrap().made, "2026-12-23", "an old copy");
        fs::write(engine.popular_path(), "{}").unwrap();
        assert!(matches!(engine.popular(), Err(EngineError::Popular(_))));
        assert!(understand(LIST.replace("\"version\":2", "\"version\":3").as_bytes()).is_err());
    }
}

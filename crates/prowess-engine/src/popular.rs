//! Popular skills: a list that the project makes once a day (see
//! `scripts/catalogue`). It is one file, the same for everybody, so asking for
//! it says nothing about the person who asks.

use crate::context::Engine;
use crate::error::EngineError;
use crate::fsx::write_atomic;
use prowess_source::Http;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const ADDRESS: &str =
    "https://raw.githubusercontent.com/fabwaseem/prowess/catalogue/catalogue.json";
const VERSION: u32 = 1;
const LARGEST: u64 = 8 * 1024 * 1024;
const FRESH: Duration = Duration::from_secs(20 * 60 * 60);
const WAIT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Popular {
    version: u32,
    /// The day it was made, such as 2026-12-23.
    pub made: String,
    pub skills: Vec<PopularSkill>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

fn understand(text: &[u8]) -> Result<Popular, String> {
    let list: Popular = serde_json::from_slice(text).map_err(|error| error.to_string())?;
    if list.version == VERSION {
        Ok(list)
    } else {
        Err("this version of Prowess is too old for it".into())
    }
}

impl Engine {
    fn popular_path(&self) -> PathBuf {
        self.cache_path().join("popular.json")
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

    const LIST: &str = r#"{"version":1,"made":"2026-12-23","installsFrom":"skills.sh","skills":[
        {"name":"a","description":"A.","source":"github:o/r","path":"skills/a","installs":5,"official":true,"danger":null}]}"#;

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
        assert!(understand(LIST.replace("\"version\":1", "\"version\":2").as_bytes()).is_err());
    }
}

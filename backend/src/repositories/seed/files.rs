//! The seed files' formats, read and checked against each other before anything is written.

use std::{fmt, fs, marker::PhantomData, path::Path};

use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, MapAccess, Visitor},
};

use crate::domain::graph::{GraphRow, SkillKinds};
use crate::ports::RepoError;

/// Everything `seed/` holds, in the shapes the writes need.
#[derive(Debug)]
pub(super) struct SeedFiles {
    pub skills: Vec<GraphRow>,
    pub kinds: SkillKinds,
    /// The 16 home stack rows in `STACK_TIERS.md` order, with their graph language if any.
    pub stacks: Vec<(String, Option<String>)>,
    /// `(from stack, to language, close | medium | far)`.
    pub distances: Vec<(String, String, &'static str)>,
    pub job_titles: Vec<String>,
}

/// `skill_kinds.json` (its `about` text is ignored).
#[derive(Deserialize)]
struct KindsFile {
    languages: Ordered<Option<String>>,
    platforms: Vec<String>,
    groups: Vec<String>,
    minor: Vec<String>,
    reversed: Vec<Reversed>,
}

/// One link `skills.json` has the wrong way round.
#[derive(Deserialize)]
struct Reversed {
    parent: String,
    child: String,
}

/// One stack's row in `stack_tiers.json`: the languages close to it, then further away.
#[derive(Deserialize)]
struct Distances {
    close: Vec<String>,
    medium: Vec<String>,
    far: Vec<String>,
}

impl SeedFiles {
    /// Reads the four files from `dir` and checks the stack rows agree.
    pub fn load(dir: &Path) -> Result<Self, RepoError> {
        let kinds: KindsFile = read(dir, "skill_kinds.json")?;
        let tiers: Ordered<Distances> = read(dir, "stack_tiers.json")?;
        let stacks = kinds.languages.0;
        let mut distances = Vec::new();
        for (from, to) in tiers.0 {
            if !stacks.iter().any(|(stack, _)| *stack == from) {
                return Err(RepoError::Corrupt(format!(
                    "stack_tiers.json: unknown stack {from}"
                )));
            }
            for (list, distance) in [(to.close, "close"), (to.medium, "medium"), (to.far, "far")] {
                distances.extend(
                    list.into_iter()
                        .map(|language| (from.clone(), language, distance)),
                );
            }
        }
        Ok(Self {
            skills: read(dir, "skills.json")?,
            kinds: SkillKinds {
                languages: stacks
                    .iter()
                    .filter_map(|(_, skill)| skill.clone())
                    .collect(),
                platforms: kinds.platforms,
                groups: kinds.groups,
                minor: kinds.minor,
                reversed: kinds
                    .reversed
                    .into_iter()
                    .map(|r| (r.parent, r.child))
                    .collect(),
            },
            stacks,
            distances,
            job_titles: read(dir, "job_titles.json")?,
        })
    }
}

/// One JSON file from `dir`; any failure names the file.
fn read<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<T, RepoError> {
    let corrupt = |error: &dyn fmt::Display| RepoError::Corrupt(format!("seed/{name}: {error}"));
    let text = fs::read_to_string(dir.join(name)).map_err(|e| corrupt(&e))?;
    serde_json::from_str(&text).map_err(|e| corrupt(&e))
}

/// A JSON object read in file order (a map would lose the `STACK_TIERS.md` order).
struct Ordered<V>(Vec<(String, V)>);

impl<'de, V: Deserialize<'de>> Deserialize<'de> for Ordered<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Collects the object's entries in order.
        struct Entries<V>(PhantomData<V>);
        impl<'de, V: Deserialize<'de>> Visitor<'de> for Entries<V> {
            type Value = Ordered<V>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    entries.push(entry);
                }
                Ok(Ordered(entries))
            }
        }
        deserializer.deserialize_map(Entries(PhantomData))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A copy of the real `seed/` in a fresh temporary folder, with some files replaced.
    pub fn seed_dir_with(replaced: &[(&str, &str)]) -> PathBuf {
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("seed");
        let dir = std::env::temp_dir().join(format!("seed-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "skills.json",
            "skill_kinds.json",
            "stack_tiers.json",
            "job_titles.json",
        ] {
            fs::copy(real.join(name), dir.join(name)).unwrap();
        }
        for (name, text) in replaced {
            fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    #[test]
    fn the_real_files_load_in_stack_tiers_order() {
        let files = SeedFiles::load(&seed_dir_with(&[])).unwrap();
        assert_eq!(files.stacks.len(), 16);
        assert_eq!(files.stacks[0].0, "TypeScript (Node.js)");
        assert_eq!(files.stacks[13].1, Some("C++".to_owned()));
        assert!(files.kinds.languages.contains(&"Golang".to_owned()));
        assert!(
            files
                .distances
                .contains(&("Python".into(), "Rust".into(), "far"))
        );
        assert_eq!(files.job_titles.len(), 21);
        assert_eq!(files.kinds.reversed[0], ("Android".into(), "Kotlin".into()));
    }

    #[test]
    fn a_missing_or_malformed_file_names_itself() {
        let missing = SeedFiles::load(Path::new("/no/such/seed")).unwrap_err();
        assert!(missing.to_string().contains("seed/skill_kinds.json"));
        let malformed = seed_dir_with(&[("job_titles.json", "{")]);
        let error = SeedFiles::load(&malformed).unwrap_err();
        assert!(error.to_string().contains("seed/job_titles.json"));
    }

    #[test]
    fn distances_from_an_unknown_stack_are_rejected() {
        let tiers = r#"{"Cobol": {"close": [], "medium": [], "far": []}}"#;
        let error = SeedFiles::load(&seed_dir_with(&[("stack_tiers.json", tiers)])).unwrap_err();
        assert!(error.to_string().contains("unknown stack Cobol"));
    }

    #[test]
    fn an_ordered_object_keeps_its_order_and_must_be_an_object() {
        let ordered: Ordered<u8> = serde_json::from_str(r#"{"b": 1, "a": 2}"#).unwrap();
        assert_eq!(ordered.0, vec![("b".into(), 1), ("a".into(), 2)]);
        let error = serde_json::from_str::<Ordered<u8>>("[1]").err().unwrap();
        assert!(error.to_string().contains("a JSON object"));
    }
}

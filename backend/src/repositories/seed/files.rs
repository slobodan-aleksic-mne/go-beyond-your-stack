//! The seed files' formats, read and checked against each other before anything is written.

use std::{fmt, fs, path::Path};

use serde::{Deserialize, de::DeserializeOwned};

use super::ordered::Ordered;

use std::collections::BTreeMap;

use crate::domain::StackDistance;
use crate::domain::graph::{GraphRow, SkillKinds};
use crate::domain::skill_content::CodeSnippets;
use crate::domain::stack_catalog::PlanFile;
use crate::domain::stack_plan::language::LanguageGoal;
use crate::ports::RepoError;

/// Everything `seed/` holds, in the shapes the writes need.
#[derive(Debug)]
pub(super) struct SeedFiles {
    /// `skills.json`, as it is.
    pub skills: Vec<GraphRow>,
    /// `skill_kinds.json`, by skill name.
    pub kinds: SkillKinds,
    /// The 16 home stack rows in `STACK_TIERS.md` order.
    pub stacks: Vec<SeedStack>,
    /// How far each stack is from the others it lists.
    pub distances: Vec<SeedDistance>,
    /// `job_titles.json`, in display order.
    pub job_titles: Vec<String>,
    /// `stack_plans.json`.
    pub plans: PlanFile,
    /// `language_goals.json`, by stack key.
    pub language_goals: BTreeMap<String, LanguageGoal>,
    /// `code_snippets.json`.
    pub snippets: CodeSnippets,
}

/// `language_goals.json` (its `about` text is ignored).
#[derive(Deserialize)]
struct GoalsFile {
    goals: BTreeMap<String, LanguageGoal>,
}

/// One home stack row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SeedStack {
    /// The row's name ("Python", "C# (.NET)").
    pub stack: String,
    /// Its language in the graph ("C#"); `None` for a row the graph lacks (Rust, Elixir).
    pub language: Option<String>,
}

/// How far `to` is from `from`; both are home stack rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SeedDistance {
    /// The home stack.
    pub from: String,
    /// The goal stack.
    pub to: String,
    /// How far apart they are.
    pub distance: StackDistance,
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

impl SeedFiles {
    /// Reads the four files from `dir` and checks the stack rows agree.
    pub fn load(dir: &Path) -> Result<Self, RepoError> {
        let kinds: KindsFile = read(dir, "skill_kinds.json")?;
        let stacks: Vec<SeedStack> = kinds
            .languages
            .0
            .into_iter()
            .map(|(stack, language)| SeedStack { stack, language })
            .collect();
        let tiers: Ordered<Ordered<Vec<String>>> = read(dir, "stack_tiers.json")?;
        let known = |name: &str| stacks.iter().any(|row| row.stack == name);
        let mut distances = Vec::new();
        let unknown = |name: &str| corrupt("stack_tiers.json", &format!("unknown stack {name}"));
        for (from, lists) in tiers.0 {
            for (key, targets) in lists.0 {
                let distance = key.parse().map_err(|e| corrupt("stack_tiers.json", &e))?;
                for to in targets {
                    if !known(&to) {
                        return Err(unknown(&to));
                    }
                    distances.push(SeedDistance {
                        from: from.clone(),
                        to,
                        distance,
                    });
                }
            }
            if !known(&from) {
                return Err(unknown(&from));
            }
        }
        Ok(Self {
            skills: read(dir, "skills.json")?,
            kinds: SkillKinds {
                languages: stacks
                    .iter()
                    .filter_map(|row| row.language.clone())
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
            plans: read(dir, "stack_plans.json")?,
            language_goals: read::<GoalsFile>(dir, "language_goals.json")?.goals,
            snippets: read(dir, "code_snippets.json")?,
        })
    }
}

/// A seed file that cannot be used, named in the error.
fn corrupt(name: &str, error: &dyn fmt::Display) -> RepoError {
    RepoError::Corrupt(format!("seed/{name}: {error}"))
}

/// One JSON file from `dir`; any failure names the file.
fn read<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<T, RepoError> {
    let text = fs::read_to_string(dir.join(name)).map_err(|e| corrupt(name, &e))?;
    serde_json::from_str(&text).map_err(|e| corrupt(name, &e))
}

#[cfg(test)]
pub(super) mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A temporary folder, removed when dropped.
    pub struct TempDir(PathBuf);

    impl std::ops::Deref for TempDir {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A copy of the real `seed/` in a fresh temporary folder, with some files replaced.
    pub fn seed_dir_with(replaced: &[(&str, &str)]) -> TempDir {
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("seed");
        let dir = std::env::temp_dir().join(format!("seed-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "skills.json",
            "skill_kinds.json",
            "stack_tiers.json",
            "job_titles.json",
            "stack_plans.json",
            "language_goals.json",
            "code_snippets.json",
        ] {
            fs::copy(real.join(name), dir.join(name)).unwrap();
        }
        for (name, text) in replaced {
            fs::write(dir.join(name), text).unwrap();
        }
        TempDir(dir)
    }

    #[test]
    fn the_real_files_load_in_stack_tiers_order() {
        let files = SeedFiles::load(&seed_dir_with(&[])).unwrap();
        assert_eq!(files.stacks.len(), 16);
        assert_eq!(files.stacks[0].stack, "TypeScript (Node.js)");
        assert_eq!(files.stacks[13].language.as_deref(), Some("C++"));
        assert!(files.kinds.languages.contains(&"Golang".to_owned()));
        let far = SeedDistance {
            from: "Python".into(),
            to: "Rust".into(),
            distance: StackDistance::Far,
        };
        assert!(files.distances.contains(&far));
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
    fn distances_between_unknown_stacks_or_of_unknown_kinds_are_rejected() {
        let cases = [
            (r#"{"Cobol": {"close": []}}"#, "unknown stack Cobol"),
            (r#"{"Python": {"far": ["Cobol"]}}"#, "unknown stack Cobol"),
            (
                r#"{"Python": {"near": ["Go"]}}"#,
                "unknown stack distance: near",
            ),
        ];
        for (tiers, message) in cases {
            let error =
                SeedFiles::load(&seed_dir_with(&[("stack_tiers.json", tiers)])).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
    }
}

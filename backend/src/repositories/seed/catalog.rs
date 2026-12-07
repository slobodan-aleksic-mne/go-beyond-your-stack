//! The stack catalog built from the seed files (the graph, the rows and the plans).

use std::path::Path;

use super::files::SeedFiles;
use crate::domain::graph;
use crate::domain::stack_catalog::{CatalogInput, StackCatalog};
use crate::ports::RepoError;

impl SeedFiles {
    /// The combined graph and the stack catalog built on it.
    pub fn catalog(&self) -> Result<(graph::Graph, StackCatalog), RepoError> {
        let graph = graph::combine(&self.skills, &self.kinds)
            .map_err(|error| RepoError::Corrupt(error.to_string()))?;
        let catalog = StackCatalog::new(CatalogInput {
            graph: graph.clone(),
            rows: self
                .stacks
                .iter()
                .map(|r| (r.stack.clone(), r.language.clone()))
                .collect(),
            distances: self
                .distances
                .iter()
                .map(|d| (d.from.clone(), d.to.clone(), d.distance))
                .collect(),
            plans: self.plans.clone(),
            language_goals: self.language_goals.clone(),
            snippets: self.snippets.clone(),
            roles: self.roles.clone(),
            keywords: self.keywords.clone(),
            job_titles: self.job_titles.clone(),
        })
        .map_err(|error| RepoError::Corrupt(error.to_string()))?;
        Ok((graph, catalog))
    }
}

/// The stack catalog from the seed files in `dir`.
pub fn catalog(dir: &Path) -> Result<StackCatalog, RepoError> {
    Ok(SeedFiles::load(dir)?.catalog()?.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::Category;
    use crate::domain::stack_catalog::{StackCatalog, goal_label, graph_key};
    use crate::domain::{SkillSource, StackDistance};
    use crate::repositories::seed::files::tests::seed_dir_with;

    fn catalog_with(replaced: &[(&str, &str)]) -> Result<StackCatalog, String> {
        let files = SeedFiles::load(&seed_dir_with(replaced)).unwrap();
        files.catalog().map(|c| c.1).map_err(|e| e.to_string())
    }

    fn labels(catalog: &StackCatalog) -> Vec<&str> {
        catalog.chains.iter().map(|c| c.label.as_str()).collect()
    }

    #[test]
    fn chains_follow_the_graph_and_typescript_follows_javascript() {
        let catalog = catalog_with(&[]).unwrap();
        let labels = labels(&catalog);
        for label in [
            "Python / Django",
            "Rust / Axum",
            "Go / Gin",
            "Kotlin / Android",
            "Elixir",
        ] {
            assert!(labels.contains(&label), "{label}");
        }
        let at = |l: &str| labels.iter().position(|x| *x == l).unwrap();
        assert_eq!(at("JavaScript / TypeScript"), at("JavaScript / Vue.js") + 1);
        assert_eq!(
            at("JavaScript / TypeScript / Angular"),
            at("JavaScript / TypeScript") + 1
        );
        assert!(
            at("JavaScript") < at("Python"),
            "JavaScript's row comes first"
        );
        assert!(
            !labels.iter().any(|l| l.contains("JSON")),
            "minor skills are no chain"
        );
        assert_eq!(catalog.rows.len(), 16);
    }

    #[test]
    fn every_goal_has_a_plan() {
        let catalog = catalog_with(&[]).unwrap();
        for key in [
            "rust",
            "rust-lang",
            "elixir",
            "elixir-lang",
            "g-python-django",
            "g-ruby",
        ] {
            assert!(catalog.plans.contains_key(key), "{key}");
        }
        assert!(
            !catalog.plans.contains_key("g-rust-axum"),
            "hand-written instead"
        );
        assert_eq!(goal_label(&catalog.plans, "rust"), "Rust / Axum");
        assert_eq!(goal_label(&catalog.plans, "node"), "TypeScript / Express");
        assert_eq!(goal_label(&catalog.plans, "nope"), "");
        assert!(catalog.descriptions["rust-lang"].starts_with("Rust"));
        let rust = &catalog.plans["rust"];
        let named = |name: &str| catalog.nodes.iter().find(|n| n.name == name).unwrap();
        assert_eq!(rust.skills[0].skill_id, named("Rust").id);
        assert_eq!(named("Cargo").source, SkillSource::Plan(Category::Tooling));
        assert_eq!(
            named("Build the Axum API").source,
            SkillSource::Plan(Category::Concept)
        );
        let ecto = &catalog.plans["elixir"].skills[2];
        assert_eq!(ecto.home_id, Some(named("Django").id));
        assert_eq!(
            catalog.distances[&("Python".into(), "Rust".into())].as_str(),
            "far"
        );
    }

    #[test]
    fn plans_built_from_the_graph_have_tooling_tests_extras_and_a_capstone() {
        let catalog = catalog_with(&[]).unwrap();
        let names = |key: &str| -> Vec<String> {
            catalog.plans[key]
                .skills
                .iter()
                .map(|s| s.name.clone())
                .collect()
        };
        assert_eq!(
            names("g-python-django"),
            [
                "Python",
                "Python packages & tooling",
                "Django",
                "Testing in Python"
            ]
        );
        let django = &catalog.plans["g-python-django"];
        assert!(django.from_graph);
        assert_eq!(django.capstone.name, "Build a Django app");
        assert_eq!(django.skills[2].needs, ["tooling"]);
        assert_eq!(
            django.skills[3].why,
            "Builds on Django, so it comes after it."
        );
        let extras: Vec<&str> = django.extras.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(extras, ["FastAPI", "Flask", "LangChain", "NumPy"]);
        assert_eq!(
            names("g-javascript")[2],
            "Cypress",
            "the graph's first test tool by name"
        );
        assert_eq!(
            names("g-javascript-jest").len(),
            3,
            "a test tool chain is its own test step"
        );
        assert_eq!(
            catalog.plans["g-ruby"].capstone.name,
            "Build a Ruby command-line tool"
        );
        let express = names("g-javascript-node-js-express-js");
        assert_eq!(&express[2..4], ["Node.js", "Express.js"]);
        assert_eq!(
            catalog.plans["g-javascript-node-js-express-js"].skills[3].needs,
            ["Node.js"]
        );
        assert!(
            catalog
                .added_nodes()
                .all(|n| n.source != SkillSource::Graph)
        );
    }

    #[test]
    fn goal_keys_spell_out_symbols() {
        assert_eq!(graph_key("C# / ASP.NET Core"), "g-csharp-asp-net-core");
        assert_eq!(graph_key("C++"), "g-cplusplus");
    }

    #[test]
    fn unknown_names_and_twice_used_names_are_refused() {
        let plans = include_str!("../../../seed/stack_plans.json");
        let cases = [
            (
                plans.replace("\"parent\": \"Golang\"", "\"parent\": \"Gopher\""),
                "Gopher",
            ),
            (
                plans.replace("\"skill\": \"TypeScript\"", "\"skill\": \"TypoScript\""),
                "TypoScript",
            ),
            (
                plans.replace("\"home\": \"Django\"", "\"home\": \"Djongo\""),
                "Djongo",
            ),
            (
                plans.replace("\"name\": \"Cargo\"", "\"name\": \"Docker\""),
                "two skills named",
            ),
        ];
        for (text, message) in cases {
            let error = catalog_with(&[("stack_plans.json", &text)]).unwrap_err();
            assert!(error.contains(message), "{error}");
        }
        let kinds = include_str!("../../../seed/skill_kinds.json")
            .replace("\"Ruby\": null", "\"Ruby\": \"Rubby\"");
        let error = catalog_with(&[("skill_kinds.json", &kinds)]).unwrap_err();
        assert!(error.contains("Rubby"), "{error}");
        let kinds = include_str!("../../../seed/skill_kinds.json")
            .replace("\"Ruby\": null", "\"Ruby\": null, \"Zig\": null");
        let error = catalog_with(&[("skill_kinds.json", &kinds)]).unwrap_err();
        assert!(error.contains("unknown skill Zig"), "{error}");
    }

    #[test]
    fn every_job_title_has_its_role_skills() {
        let catalog = catalog_with(&[]).unwrap();
        assert_eq!(catalog.roles.len(), 21);
        assert!(catalog.roles.values().all(|r| (2..=5).contains(&r.len())));
        let roles = include_str!("../../../seed/role_skills.json");
        let cases = [
            (
                roles.replace("\"Tech Lead\": [", "\"Lead\": ["),
                "no skills for role Tech Lead",
            ),
            (
                roles.replace("\"skill\": \"Jira\"", "\"skill\": \"Jirra\""),
                "unknown skill Jirra",
            ),
            (
                roles.replace("\"skill\": \"Jira\"", "\"skill\": \"Redis\""),
                "unknown skill Redis",
            ),
        ];
        for (text, message) in cases {
            let error = catalog_with(&[("role_skills.json", &text)]).unwrap_err();
            assert!(error.contains(message), "{error}");
        }
    }

    #[test]
    fn project_keywords_name_graph_skills() {
        assert_eq!(catalog_with(&[]).unwrap().keywords.len(), 16);
        let words = include_str!("../../../seed/project_keywords.json");
        let words = words.replace("\"skill\": \"Redis\"", "\"skill\": \"Reddis\"");
        let error = catalog_with(&[("project_keywords.json", &words)]).unwrap_err();
        assert!(error.contains("unknown skill Reddis"), "{error}");
    }

    #[test]
    fn a_stack_without_a_language_goal_has_no_language_plan() {
        let goals =
            include_str!("../../../seed/language_goals.json").replace("\"go\": {", "\"gone\": {");
        let catalog = catalog_with(&[("language_goals.json", &goals)]).unwrap();
        assert!(catalog.plans.contains_key("go") && !catalog.plans.contains_key("go-lang"));
    }

    #[test]
    fn home_stacks_read_older_labels_and_show_their_distances() {
        let catalog = catalog_with(&[]).unwrap();
        let label = |raw: &str| catalog.home_chain(raw).map(|c| c.label.as_str());
        assert_eq!(label("Python / Django"), Some("Python / Django"));
        assert_eq!(
            label("TypeScript / Angular"),
            Some("JavaScript / TypeScript / Angular")
        );
        assert_eq!(
            label("Node.js / Express"),
            Some("JavaScript / Node.js / Express.js")
        );
        assert_eq!(label("C# (.NET)"), Some("C#"));
        assert_eq!(label(""), None);
        assert_eq!(label("Cobol"), None);
        let choices = catalog.home_choices();
        let js = &choices[0];
        assert_eq!(
            js.description,
            "Close to Python, PHP · far from Rust, Elixir"
        );
        assert_eq!((js.hint.as_deref(), js.depth), (Some("Language"), 0));
        let express = choices
            .iter()
            .find(|c| c.label.ends_with("Express.js"))
            .unwrap();
        assert_eq!(express.detail, "JavaScript → Node.js → Express.js");
        assert_eq!(express.hint, None);
        let card = catalog.home_card("Python / Django").unwrap();
        assert_eq!(card.kind, "Framework on Python");
        assert_eq!(
            card.summary,
            "Close: TypeScript (Node.js), PHP · Medium: Java, Kotlin, Go · Far: Rust, Elixir"
        );
        assert_eq!(card.skills.len(), 2);
        let rust = catalog.home_card("Rust").unwrap();
        assert!(rust.description.starts_with("The language you know best"));
        assert!(catalog.home_card("Cobol").is_none());
        let empty = catalog_with(&[("stack_tiers.json", "{}")]).unwrap();
        let ruby = empty.home_card("Ruby").unwrap();
        assert!(ruby.summary.contains("Close: —"), "{}", ruby.summary);
    }

    #[test]
    fn goal_stacks_leave_out_the_home_row_and_rank_by_distance() {
        let catalog = catalog_with(&[]).unwrap();
        let goals = catalog.goal_choices("Python / Django");
        assert!(goals.iter().all(|g| !g.label.starts_with("Python")));
        let find = |value: &str| goals.iter().find(|g| g.value == value).unwrap();
        let elixir = find("elixir");
        assert_eq!(
            elixir.hint.as_deref(),
            Some("Framework · Far · 38% head start")
        );
        assert_eq!(
            elixir.description,
            "Phoenix on Elixir, with carry-over notes from your stack."
        );
        assert!(
            elixir
                .detail
                .starts_with("38% head start · 8 core skills · Elixir syntax")
        );
        assert_eq!(
            find("rust-lang").hint.as_deref(),
            Some("Language · Far · 26% head start")
        );
        assert_eq!(
            find("g-javascript-typescript").hint.as_deref(),
            Some("Language · Close · 0% head start")
        );
        assert_eq!(
            find("g-ruby").description,
            "Ruby on its own: the language, its tests and a small tool."
        );
        assert_eq!(
            find("g-php-wordpress").description,
            "WordPress on PHP, from the skill graph."
        );
        let at = |value: &str| goals.iter().position(|g| g.value == value).unwrap();
        assert!(at("php") < at("java") && at("java") < at("elixir"));
        let all = catalog.goal_choices("");
        assert_eq!(
            all.iter()
                .find(|g| g.value == "elixir")
                .unwrap()
                .hint
                .as_deref(),
            Some("Framework · 38% head start")
        );
        assert!(all.iter().any(|g| g.label == "Python / Django"));
        let one = catalog.goal_choices("JavaScript");
        assert_eq!(
            one.iter()
                .find(|g| g.value == "php")
                .unwrap()
                .hint
                .as_deref(),
            Some("Framework · Close · 0% head start")
        );
    }

    #[test]
    fn distances_follow_the_tiers_table() {
        let catalog = catalog_with(&[]).unwrap();
        assert_eq!(
            catalog
                .distance("TypeScript (Node.js)", "g-javascript")
                .map(StackDistance::label),
            Some("Close")
        );
        assert_eq!(
            catalog
                .distance("Python", "g-ruby")
                .map(StackDistance::label),
            Some("Far"),
            "unlisted is far"
        );
        assert_eq!(
            catalog.distance("", "rust"),
            None,
            "no home stack, no distance"
        );
        assert_eq!(catalog.distance("Python", "nope"), None);
        assert_eq!(catalog.goal_row("elixir"), Some("Elixir"));
    }
}

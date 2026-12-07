//! A skill's category on Profile (the Skills panel groups by it), and the groups themselves.

/// What kind of skill this is for the reader: a language, a framework, a database…
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// A programming or markup language (the 16 home languages, CSS, HTML).
    Language,
    /// What builds on a language or a platform (Django, React.js).
    Framework,
    /// A library (AI).
    Library,
    /// A runtime (Node.js, .NET).
    Runtime,
    /// A database (SQL, PostgreSQL).
    Database,
    /// A message broker.
    Messaging,
    /// DevOps.
    DevOps,
    /// A tool with no parent (Git, Docker).
    Tooling,
    /// A cloud (AWS).
    Cloud,
    /// Testing.
    Testing,
    /// A concept (API, Project Management).
    Concept,
    /// A skill the user named.
    Custom,
}

/// A Profile group: its id, its title and the categories it holds, in display order.
pub const GROUPS: [(&str, &str, &[Category]); 6] = [
    ("languages", "Languages", &[Category::Language]),
    (
        "frameworks",
        "Frameworks",
        &[Category::Framework, Category::Library, Category::Runtime],
    ),
    ("data", "Data", &[Category::Database, Category::Messaging]),
    (
        "tools",
        "Tools and DevOps",
        &[
            Category::DevOps,
            Category::Tooling,
            Category::Cloud,
            Category::Testing,
        ],
    ),
    ("concepts", "Concepts", &[Category::Concept]),
    ("custom", "Custom skills", &[Category::Custom]),
];

/// Every category.
const ALL: [Category; 12] = [
    Category::Language,
    Category::Framework,
    Category::Library,
    Category::Runtime,
    Category::Database,
    Category::Messaging,
    Category::DevOps,
    Category::Tooling,
    Category::Cloud,
    Category::Testing,
    Category::Concept,
    Category::Custom,
];

impl Category {
    /// The category named in the graph for a skill by its name, if any (SQL → Database).
    #[must_use]
    pub fn by_name(name: &str) -> Option<Self> {
        Some(match name {
            "SQL" | "NoSQL" => Self::Database,
            "Node.js" | ".NET" => Self::Runtime,
            "CSS" | "HTML" => Self::Language,
            "AWS" | "Azure" | "Google Cloud" => Self::Cloud,
            "DevOps" => Self::DevOps,
            // Test tools the graph files under a language (Jest, Cypress) or nowhere (Selenium).
            "QA" | "Automation Testing" | "Jest" | "Cypress" | "Selenium" => Self::Testing,
            "Project Management" | "API" => Self::Concept,
            "AI" => Self::Library,
            _ => return None,
        })
    }

    /// The text the API sends ("Framework").
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Language => "Language",
            Self::Framework => "Framework",
            Self::Library => "Library",
            Self::Runtime => "Runtime",
            Self::Database => "Database",
            Self::Messaging => "Messaging",
            Self::DevOps => "DevOps",
            Self::Tooling => "Tooling",
            Self::Cloud => "Cloud",
            Self::Testing => "Testing",
            Self::Concept => "Concept",
            Self::Custom => "Custom",
        }
    }

    /// The category `as_str` names, if any.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        ALL.into_iter().find(|c| c.as_str() == text)
    }

    /// A plan's category label ("Tool", "Data") as a Profile category.
    #[must_use]
    pub fn from_plan(label: &str) -> Self {
        match label {
            "Language" => Self::Language,
            "Framework" => Self::Framework,
            "Data" | "Database" => Self::Database,
            "Testing" => Self::Testing,
            "Concept" => Self::Concept,
            _ => Self::Tooling,
        }
    }

    /// The id of the Profile group that holds this category.
    #[must_use]
    pub fn group(self) -> &'static str {
        GROUPS
            .iter()
            .find(|(_, _, categories)| categories.contains(&self))
            .map_or("custom", |(id, _, _)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_parse_from_their_text_and_from_plan_labels() {
        for category in ALL {
            assert_eq!(Category::parse(category.as_str()), Some(category));
        }
        assert_eq!(Category::parse("Nope"), None);
        let plan = [
            "Language",
            "Framework",
            "Data",
            "Database",
            "Testing",
            "Concept",
            "Tool",
        ];
        let expected = [
            Category::Language,
            Category::Framework,
            Category::Database,
            Category::Database,
            Category::Testing,
            Category::Concept,
            Category::Tooling,
        ];
        assert_eq!(plan.map(Category::from_plan), expected);
    }

    #[test]
    fn named_skills_have_their_category() {
        assert_eq!(Category::by_name("SQL"), Some(Category::Database));
        assert_eq!(Category::by_name("Jest"), Some(Category::Testing));
        assert_eq!(Category::by_name("Django"), None);
    }

    #[test]
    fn every_category_belongs_to_one_group() {
        let all = [
            Category::Language,
            Category::Framework,
            Category::Library,
            Category::Runtime,
            Category::Database,
            Category::Messaging,
            Category::DevOps,
            Category::Tooling,
            Category::Cloud,
            Category::Testing,
            Category::Concept,
            Category::Custom,
        ];
        let groups: Vec<_> = all.iter().map(|c| (c.as_str(), c.group())).collect();
        assert_eq!(groups[0], ("Language", "languages"));
        assert_eq!(groups[3], ("Runtime", "frameworks"));
        assert_eq!(groups[5], ("Messaging", "data"));
        assert_eq!(groups[9], ("Testing", "tools"));
        assert_eq!(groups[10], ("Concept", "concepts"));
        assert_eq!(groups[11], ("Custom", "custom"));
        let names: Vec<_> = all.iter().map(|c| c.as_str()).collect();
        assert_eq!(names.len(), 12);
        assert!(names.contains(&"Framework") && names.contains(&"DevOps"));
        assert!(names.contains(&"Library") && names.contains(&"Database"));
        assert!(names.contains(&"Tooling") && names.contains(&"Cloud"));
    }
}

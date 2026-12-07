//! Which logo a stack's badge shows.

/// Simple-icons slugs by stack part, lowercase.
const SLUGS: [(&str, &str); 47] = [
    ("php", "php"),
    ("laravel", "laravel"),
    ("wordpress", "wordpress"),
    ("python", "python"),
    ("django", "django"),
    ("fastapi", "fastapi"),
    ("flask", "flask"),
    ("numpy", "numpy"),
    ("pandas", "pandas"),
    ("langchain", "langchain"),
    ("rust", "rust"),
    ("go", "go"),
    ("golang", "go"),
    ("gin", "gin"),
    ("kotlin", "kotlin"),
    ("ktor", "ktor"),
    ("android", "android"),
    ("java", "openjdk"),
    ("spring boot", "springboot"),
    ("c#", "dotnet"),
    (".net", "dotnet"),
    (".net core", "dotnet"),
    ("asp.net core", "dotnet"),
    ("elixir", "elixir"),
    ("phoenix", "phoenixframework"),
    ("typescript", "typescript"),
    ("javascript", "javascript"),
    ("node.js", "nodedotjs"),
    ("express", "express"),
    ("express.js", "express"),
    ("nest.js", "nestjs"),
    ("next.js", "nextdotjs"),
    ("react.js", "react"),
    ("react native", "react"),
    ("vue.js", "vuedotjs"),
    ("angular", "angular"),
    ("jest", "jest"),
    ("cypress", "cypress"),
    ("ruby", "ruby"),
    ("rails", "rubyonrails"),
    ("swift", "swift"),
    ("dart", "dart"),
    ("flutter", "flutter"),
    ("scala", "scala"),
    ("c++", "cplusplus"),
    ("clojure", "clojure"),
    ("ring", "clojure"),
];

/// The logo of the stack titled `title`: its framework's, or its language's when the framework
/// has none (Rust for "Rust / Axum"); `None` for no logo.
#[must_use]
pub fn stack_icon(title: &str) -> Option<&'static str> {
    let title = title.to_lowercase();
    (title.split(" / ").collect::<Vec<_>>().into_iter().rev())
        .find_map(|part| SLUGS.iter().find(|(name, _)| *name == part))
        .map(|(_, slug)| *slug)
}

#[cfg(test)]
mod tests {
    use super::stack_icon;

    #[test]
    fn the_framework_first_then_the_language() {
        assert_eq!(stack_icon("PHP / Laravel"), Some("laravel"));
        assert_eq!(stack_icon("Rust / Axum"), Some("rust"));
        assert_eq!(stack_icon("Cobol"), None);
    }
}

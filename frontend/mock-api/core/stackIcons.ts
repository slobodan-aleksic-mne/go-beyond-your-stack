// Mock only. Which logo a stack's badge shows: the framework's (Laravel for "PHP / Laravel"), or
// its language's when the framework has none (Rust for "Rust / Axum"). Names are simple-icons
// slugs; null for no logo (the badge shows a medal instead).
const SLUGS: Record<string, string> = {
  php: "php",
  laravel: "laravel",
  wordpress: "wordpress",
  python: "python",
  django: "django",
  fastapi: "fastapi",
  flask: "flask",
  numpy: "numpy",
  pandas: "pandas",
  langchain: "langchain",
  rust: "rust",
  go: "go",
  golang: "go",
  gin: "gin",
  kotlin: "kotlin",
  ktor: "ktor",
  android: "android",
  java: "openjdk",
  "spring boot": "springboot",
  "c#": "dotnet",
  ".net": "dotnet",
  ".net core": "dotnet",
  "asp.net core": "dotnet",
  elixir: "elixir",
  phoenix: "phoenixframework",
  typescript: "typescript",
  javascript: "javascript",
  "node.js": "nodedotjs",
  express: "express",
  "express.js": "express",
  "nest.js": "nestjs",
  "next.js": "nextdotjs",
  "react.js": "react",
  "react native": "react",
  "vue.js": "vuedotjs",
  angular: "angular",
  jest: "jest",
  cypress: "cypress",
  ruby: "ruby",
  rails: "rubyonrails",
  swift: "swift",
  dart: "dart",
  flutter: "flutter",
  scala: "scala",
  "c++": "cplusplus",
  clojure: "clojure",
  ring: "clojure",
};

/** The logo slug for a stack title, from its last part back to its language. */
export function stackIcon(title: string): string | null {
  const parts = title.toLowerCase().split(" / ").reverse();
  for (const p of parts) if (SLUGS[p]) return SLUGS[p];
  return null;
}

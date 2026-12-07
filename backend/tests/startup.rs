//! The real server binary: it starts, serves and stops cleanly on SIGTERM, and it refuses to
//! start without a usable configuration or database, saying why.

use std::{
    io::{BufRead, BufReader},
    process::{Command, Output, Stdio},
};

use sqlx::PgPool;

/// The built binary with only the given variables (no `.env`, no inherited `RUST_LOG`).
fn binary(vars: &[(&str, &str)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_backend"));
    command.env_clear().envs(vars.iter().copied());
    if let Ok(profile) = std::env::var("LLVM_PROFILE_FILE") {
        command.env("LLVM_PROFILE_FILE", profile);
    }
    command
}

/// Runs the binary to its end.
fn start(vars: &[(&str, &str)]) -> Output {
    binary(vars).output().unwrap()
}

#[sqlx::test(migrations = false)]
async fn starts_serves_and_stops_cleanly_on_sigterm(pool: PgPool) {
    let base = std::env::var("DATABASE_URL").unwrap();
    let (base, query) = base
        .split_once('?')
        .map_or((base.as_str(), ""), |(u, q)| (u, q));
    let database = pool.connect_options().get_database().unwrap().to_owned();
    let mut url = format!("{}/{database}", base.rsplit_once('/').unwrap().0);
    if !query.is_empty() {
        url = format!("{url}?{query}");
    }
    let seed = concat!(env!("CARGO_MANIFEST_DIR"), "/seed");
    let vars = [
        ("DATABASE_URL", url.as_str()),
        ("PORT", "0"),
        ("SEED_DIR", seed),
    ];
    let mut server = binary(&vars).stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(server.stdout.take().unwrap()).lines();
    let listening = lines
        .by_ref()
        .map_while(Result::ok)
        .find(|line| line.contains("listening"));
    assert!(listening.is_some(), "the server never listened");
    Command::new("kill")
        .args(["-TERM", &server.id().to_string()])
        .status()
        .unwrap();
    assert!(server.wait().unwrap().success());
    assert!(
        lines
            .map_while(Result::ok)
            .any(|line| line.contains("shutting down"))
    );
}

fn log(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn a_missing_configuration_stops_the_start() {
    let output = start(&[]);
    assert!(!output.status.success());
    assert!(log(&output).contains("missing environment variable DATABASE_URL"));
}

#[test]
fn an_unreachable_database_stops_the_start() {
    let output = start(&[("DATABASE_URL", "postgres://nobody@127.0.0.1:1/none")]);
    assert!(!output.status.success());
    assert!(log(&output).contains("database: "));
}

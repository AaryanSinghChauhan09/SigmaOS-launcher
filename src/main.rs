//! SigmaOS-launcher — app launcher CLI.
//!
//! Commands:
//!   search <query>     fuzzy-search the default app catalog
//!   launch <id>        launch an app (spawns exec_path detached)
//!   recent             list recently used apps
//!   pinned             list pinned apps
//!   apps               list all registered apps

use sigmaos_launcher::{init_default_apps, AppLauncher, MatchType, SearchResult};
use std::process::ExitCode;

fn match_str(m: MatchType) -> &'static str {
    match m {
        MatchType::Exact => "exact",
        MatchType::Prefix => "prefix",
        MatchType::Fuzzy => "fuzzy",
        _ => "other",
    }
}

fn print_results(l: &AppLauncher, results: &[SearchResult]) {
    for r in results {
        println!(
            "{:>5} {:<6} {} ({}) -> {}",
            r.score,
            match_str(r.match_type),
            r.app.name,
            r.app.id,
            r.app.exec_path
        );
    }
    let _ = l;
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: launcher search|launch|recent|pinned|apps ...");
        return ExitCode::from(2);
    }
    let mut l = init_default_apps();
    match args[0].as_str() {
        "search" => {
            let q = args.get(1).map(String::as_str).unwrap_or("");
            let results = l.search(q);
            if results.is_empty() {
                println!("no matches for {q:?}");
            } else {
                print_results(&l, &results);
            }
            ExitCode::SUCCESS
        }
        "launch" => {
            let Some(id) = args.get(1) else {
                eprintln!("usage: launcher launch <id>");
                return ExitCode::from(2);
            };
            match l.launch_app(id) {
                Ok(()) => {
                    println!("launched {id}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("launch failed: {e:?}");
                    ExitCode::FAILURE
                }
            }
        }
        "recent" => {
            for a in l.get_recent_apps() {
                println!("{} ({})", a.name, a.id);
            }
            ExitCode::SUCCESS
        }
        "pinned" => {
            for a in l.get_pinned_apps() {
                println!("{} ({})", a.name, a.id);
            }
            ExitCode::SUCCESS
        }
        "apps" => {
            for a in l.get_suggested_apps() {
                println!("{} ({})", a.name, a.id);
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}

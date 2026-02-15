use std::env;
// use std::fs;
use std::path::Path;

enum Command {
    Find { term: String, root: String },
    Help,
    TopicHelp,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = match parse_args(&args) {
        Ok(cmd) => cmd,
        Err(msg) => {
            eprintln!("{msg}");
            eprintln!();
            print_global_help();
            return;
        }
    };

    match command {
        Command::Help => {
            print_global_help();
        }
        Command::TopicHelp => {
            print_find_usage();
        }
        Command::Find { term, root } => {
            println!("Searching for '{term}' under '{root}'");
            let root_path = Path::new(&root);
            visit_dirs(root_path);
        }
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.len() < 2 {
        return Ok(Command::Help);
    }

    let cmd = args[1].as_str();
    match cmd {
        "help" | "--help" | "-h" => Ok(Command::Help),
        "find" => parse_find(args),
        _ => Err(format!("Unknown command: {cmd}")),
    }
}

fn parse_find(args: &[String]) -> Result<Command, String> {
    if args.len() < 3 {
        return Err("Missing search term for `find`.".to_string());
    }

    let term_or_help = args[2].as_str();

    if term_or_help == "--help" || term_or_help == "-h" {
        return Ok(Command::TopicHelp);
    }

    let term = args[2].clone();

    let root = args.get(3).map(|s| s.as_str()).unwrap_or(".").to_string();

    Ok(Command::Find { term, root })
}

fn print_global_help() {
    println!("Usage:");
    println!("  ws <command> [args]");
    println!();
    println!("Commands:");
    println!("  find <term> [root]    Search for <term> under [root] (default: .)");
    println!("  help                 Show this help");
    println!();
    println!("Help:");
    println!("  ws help");
    println!("  ws find --help");
}

fn print_find_usage() {
    println!("Usage:");
    println!("  ws find <term> [root]");
    println!();
    println!("Examples:");
    println!("  ws find hello");
    println!("  ws find hello ./src");
    println!();
    println!("Notes:");
    println!("  [root] defaults to '.' (current directory).");
}

fn visit_dirs(_path: &Path) {
    panic!("Not implemented");
}

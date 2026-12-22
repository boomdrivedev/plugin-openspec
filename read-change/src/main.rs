//! `read-change <name>`: prints the facts of the OpenSpec change `name` as
//! one JSON object, read from the folder it runs in. What it cannot read
//! it says on standard error, with a status other than 0 and no answer.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let [name] = arguments.as_slice() else {
        eprintln!("usage: read-change <name>");
        return ExitCode::from(2);
    };
    let tree = Path::new(".");
    let answer = read_change::read(tree, name, &|arguments| {
        read_change::openspec::ask(tree, arguments)
    })
    .and_then(|facts| serde_json::to_string(&facts).map_err(|error| error.to_string()));
    match answer {
        Ok(facts) => {
            println!("{facts}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("read-change: {reason}");
            ExitCode::FAILURE
        }
    }
}

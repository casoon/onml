use onml::{author::Brief, emotion::Capabilities, *};
use std::{
    env,
    fs::File,
    io::{self, Read},
    process::ExitCode,
};
const USAGE: &str = "onml validate [--json] FILE
onml validate --recursive FILE
onml sort FILE | bundle FILE | order FILE
onml schema --json
onml author-schema | list-schema | capability-schema
onml create-list LIST.json
onml create BRIEF.json
onml plan [--strict] CAPABILITIES.json FILE
onml xhtml FILE | ssml [--json] FILE
onml --version
Use - for stdin except with --recursive, bundle and order, which require a file path.";

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("onml: {e}");
            ExitCode::from(2)
        }
    }
}
fn read(path: &str) -> io::Result<Vec<u8>> {
    let input: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(path)?)
    };
    let mut bytes = Vec::new();
    input
        .take(MAX_INPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
fn json<T: serde::de::DeserializeOwned>(path: &str) -> io::Result<T> {
    let input = read(path)?;
    if input.len() > MAX_INPUT_BYTES {
        return Err(io::Error::other("JSON too large"));
    }
    serde_json::from_slice(&input).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "invalid JSON input at {}:{}; check the input schema",
                e.line(),
                e.column()
            ),
        )
    })
}

fn run() -> io::Result<bool> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let argv = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (cmd, path, report) = match argv.as_slice() {
        ["--help" | "-h"] => {
            println!("{USAGE}");
            return Ok(true);
        }
        ["--version" | "-V"] => {
            println!("onml {}", env!("CARGO_PKG_VERSION"));
            return Ok(true);
        }
        ["schema", "--json"] => {
            println!("{}", schema_json());
            return Ok(true);
        }
        ["author-schema"] => {
            println!("{}", author::input_schema());
            return Ok(true);
        }
        ["capability-schema"] => {
            println!("{}", schemars::schema_for!(Capabilities).as_value());
            return Ok(true);
        }
        ["list-schema"] => {
            println!("{}", author::list_schema());
            return Ok(true);
        }
        [cmd @ ("create" | "create-list"), path] => {
            let result = if *cmd == "create" {
                json::<Brief>(path)?.compile()
            } else {
                json::<author::ListBrief>(path)?.compile()
            };
            return match result {
                Ok(xml) => {
                    print!("{xml}");
                    Ok(true)
                }
                Err(errors) => {
                    eprintln!("{}", diagnostics_json(&errors));
                    Ok(false)
                }
            };
        }
        ["sort", path] => {
            return match parse_work(&read(path)?) {
                Ok(work) => {
                    print!("{}", work.to_xml());
                    Ok(true)
                }
                Err(d) => {
                    eprintln!("{}", diagnostics_json(&d));
                    Ok(false)
                }
            };
        }
        ["validate", "--recursive", file] => return project("validate", file),
        [cmd @ ("bundle" | "order"), file] => return project(cmd, file),
        ["plan", caps, file] => return plan(caps, file, false),
        ["plan", "--strict", caps, file] => return plan(caps, file, true),
        ["validate", "--json", path] | ["validate", path, "--json"] => ("validate", *path, true),
        ["ssml", "--json", path] | ["ssml", path, "--json"] => ("ssml", *path, true),
        [cmd @ ("validate" | "xhtml" | "ssml"), path] => (*cmd, *path, false),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    };
    let bytes = read(path)?;
    let result = if cmd == "validate" {
        parse_work(&bytes).map(|work| match work {
            list::Work::Book(d) => Some(*d),
            list::Work::List(_) => None,
        })
    } else {
        parse_bytes(&bytes).map(Some)
    };
    let legacy = result
        .as_ref()
        .ok()
        .and_then(|doc| doc.as_ref())
        .and_then(|doc| doc.legacy.0);
    if report && cmd == "ssml" {
        match &result {
            Ok(Some(doc)) => {
                let export = to_ssml(doc);
                println!(
                    "{}",
                    Json::obj([
                        ("ssml", Json::str(&export.ssml)),
                        ("report", export.report.to_json()),
                    ])
                );
            }
            Err(errors) => {
                eprintln!("{}", diagnostics_json(errors));
            }
            Ok(None) => {}
        }
        return Ok(result.is_ok());
    }
    if report {
        println!(
            "{}",
            Json::obj([
                ("valid", Json::Bool(result.is_ok())),
                (
                    "diagnostics",
                    diagnostics_json(result.as_ref().err().map_or(&[], Vec::as_slice))
                ),
                (
                    "warnings",
                    Json::arr(legacy.map(|l| Json::str(l.warning_code())))
                ),
            ])
        );
    } else {
        if let Some(l) = legacy {
            eprintln!("{}", l.warning_message());
        }
        match &result {
            Ok(None) => println!("OK"),
            Ok(Some(doc)) => match cmd {
                "xhtml" => print!("{}", to_xhtml(doc)),
                "ssml" => print!("{}", to_ssml(doc).ssml),
                _ => println!("OK"),
            },
            Err(errors) => {
                for err in errors {
                    eprintln!("{err}");
                }
            }
        }
    }
    Ok(result.is_ok())
}

fn plan(caps: &str, file: &str, strict: bool) -> io::Result<bool> {
    let caps: Capabilities = json(caps)?;
    if !caps.validate() {
        return Err(io::Error::other("invalid emotion capabilities"));
    }
    let doc = match parse_bytes(&read(file)?) {
        Ok(doc) => doc,
        Err(diags) => {
            eprintln!("{}", diagnostics_json(&diags));
            return Ok(false);
        }
    };
    let mut changed = false;
    let mut segments = vec![];
    for segment in resolve_document(&doc) {
        let r = segment.resolved;
        let requested = r.emotion.as_deref();
        let blend = r.blend.as_deref();
        let (selected, secondary) = requested.map_or((None, None), |p| caps.select(p, blend));
        let fallback = (requested, blend) != (selected, secondary);
        changed |= fallback;
        segments.push(serde_json::json!({"id":segment.id,"role":segment.role,"requested":[requested,blend],"selected":[selected,secondary],"fallback":fallback}));
    }
    let accepted = !(strict && changed);
    println!(
        "{}",
        serde_json::json!({"model":caps.model,"accepted":accepted,"segments":segments})
    );
    Ok(accepted)
}

fn project(cmd: &str, file: &str) -> io::Result<bool> {
    let work = match list::resolve(std::path::Path::new(file)) {
        Ok(work) => work,
        Err(problem) => {
            eprintln!(
                "{}",
                Json::obj([
                    ("path", Json::arr(problem.path.iter().map(Json::str))),
                    ("diagnostics", diagnostics_json(&problem.diagnostics))
                ])
            );
            return Ok(false);
        }
    };
    match cmd {
        "order" => {
            let mut books = Vec::new();
            collect_order(&work, &mut vec![], &mut books);
            println!("{}", Json::Arr(books));
        }
        "bundle" => {
            let xml = work.to_xml();
            if let Err(d) = parse_work(xml.as_bytes()) {
                eprintln!("{}", diagnostics_json(&d));
                return Ok(false);
            }
            print!("{xml}");
        }
        _ => println!("OK"),
    }
    Ok(true)
}
fn collect_order(work: &list::Work, path: &mut Vec<String>, books: &mut Vec<Json>) {
    match work {
        list::Work::Book(doc) => books.push(Json::obj([
            ("path", Json::arr(path.iter().map(Json::str))),
            ("title", Json::str(&doc.meta.title)),
        ])),
        list::Work::List(list) => {
            for e in &list.entries {
                if let list::Target::Inline(child) = &e.target {
                    path.push(e.id.clone());
                    collect_order(child, path, books);
                    path.pop();
                }
            }
        }
    }
}

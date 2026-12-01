use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use tmpf_lib::{create_temp, run_command};

const HELP: &str = r#"tmpf - create a locked temporary file

USAGE:
    tmpf [OPTIONS]

OPTIONS:
    --keep              Leave the file on disk after exit
    --command CMD       Run CMD with the temp path as final argument
    --content TEXT      Write TEXT before running the command
    --suffix EXT        Append EXT to the generated name
    --prefix NAME       Prefix for the generated name (default: tmpf-)
    --dir PATH          Directory for the temp file
    -h, --help          Print this help
"#;

struct Options {
    keep: bool,
    command: Option<String>,
    content: Option<String>,
    suffix: String,
    prefix: String,
    dir: Option<PathBuf>,
    help: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            keep: false,
            command: None,
            content: None,
            suffix: String::new(),
            prefix: String::from("tmpf-"),
            dir: None,
            help: false,
        }
    }
}

fn main() -> ExitCode {
    let opts = match parse_args(env::args().skip(1)) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("tmpf: {message}");
            eprintln!("run 'tmpf --help' for usage");
            return ExitCode::from(2);
        }
    };

    if opts.help {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }

    let mut temp = match create_temp(&opts.prefix, &opts.suffix, opts.dir.as_deref()) {
        Ok(temp) => temp,
        Err(error) => {
            eprintln!("tmpf: create: {error}");
            return ExitCode::from(1);
        }
    };

    if let Some(content) = opts.content.as_deref() {
        if let Err(error) = temp.write_all(content.as_bytes()) {
            eprintln!("tmpf: write: {error}");
            return ExitCode::from(1);
        }
    }

    if opts.keep {
        temp.keep();
    }

    if let Some(command) = opts.command.as_deref() {
        match run_command(command, temp.path()) {
            Ok(status) if status.success() => {}
            Ok(status) => {
                let code = status.code().unwrap_or(1).clamp(0, 255) as u8;
                return ExitCode::from(code);
            }
            Err(error) => {
                eprintln!("tmpf: command: {error}");
                return ExitCode::from(1);
            }
        }
        if opts.keep {
            eprintln!("kept: {}", temp.path().display());
        }
    } else {
        println!("{}", temp.path().display());
    }

    ExitCode::SUCCESS
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut opts = Options::default();
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--keep" => opts.keep = true,
            "--help" | "-h" => opts.help = true,
            "--command" => opts.command = Some(next_value(&mut args, "--command")?),
            "--content" => opts.content = Some(next_value(&mut args, "--content")?),
            "--suffix" => opts.suffix = next_value(&mut args, "--suffix")?,
            "--prefix" => opts.prefix = next_value(&mut args, "--prefix")?,
            "--dir" => opts.dir = Some(PathBuf::from(next_value(&mut args, "--dir")?)),
            other if other.starts_with("--") => return Err(format!("unknown option: {other}")),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }

    Ok(opts)
}

fn next_value<I>(args: &mut I, flag: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    args.next().ok_or_else(|| format!("missing value for {flag}"))
}

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const HELP: &str = r#"WinMac - Wine and SteamCMD wrapper for macOS

Usage:
  winmac check
  winmac steamcmd install <app_id> [--dir <path>] [--dry-run]
  winmac wine run <exe> [args...] [--prefix <path>] [--dry-run]
  winmac help

Environment:
  WINMAC_WINE       Wine executable to use. Defaults to "wine".
  WINMAC_STEAMCMD   SteamCMD executable to use. Defaults to "steamcmd".
  WINMAC_LIBRARY    Default game install directory. Defaults to "./library".
  WINEPREFIX        Wine prefix. Used unless --prefix is provided.
"#;

#[derive(Debug, PartialEq, Eq)]
enum AppCommand {
    Help,
    Check,
    SteamInstall {
        app_id: String,
        install_dir: PathBuf,
        dry_run: bool,
    },
    WineRun {
        exe: PathBuf,
        args: Vec<OsString>,
        prefix: Option<PathBuf>,
        dry_run: bool,
    },
}

#[derive(Debug)]
struct Config {
    wine: OsString,
    steamcmd: OsString,
    default_library: PathBuf,
}

fn main() -> ExitCode {
    let config = Config::from_env();
    let args = env::args_os().skip(1).collect::<Vec<_>>();

    match parse_args(args, &config) {
        Ok(AppCommand::Help) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(AppCommand::Check) => check_environment(&config),
        Ok(AppCommand::SteamInstall {
            app_id,
            install_dir,
            dry_run,
        }) => run_or_print(
            CommandSpec::new(config.steamcmd.clone()).args([
                OsString::from("+force_install_dir"),
                install_dir.into_os_string(),
                OsString::from("+login"),
                OsString::from("anonymous"),
                OsString::from("+app_update"),
                OsString::from(app_id),
                OsString::from("validate"),
                OsString::from("+quit"),
            ]),
            dry_run,
        ),
        Ok(AppCommand::WineRun {
            exe,
            args,
            prefix,
            dry_run,
        }) => {
            let mut spec = CommandSpec::new(config.wine.clone()).arg(exe.into_os_string());
            spec.args.extend(args);
            if let Some(prefix) = prefix {
                spec.env
                    .push((OsString::from("WINEPREFIX"), prefix.into_os_string()));
            }
            run_or_print(spec, dry_run)
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

impl Config {
    fn from_env() -> Self {
        Self {
            wine: env::var_os("WINMAC_WINE").unwrap_or_else(|| OsString::from("wine")),
            steamcmd: env::var_os("WINMAC_STEAMCMD").unwrap_or_else(|| OsString::from("steamcmd")),
            default_library: env::var_os("WINMAC_LIBRARY")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("library")),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CommandSpec {
    program: OsString,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
}

impl CommandSpec {
    fn new(program: OsString) -> Self {
        Self {
            program,
            args: Vec::new(),
            env: Vec::new(),
        }
    }

    fn arg(mut self, arg: OsString) -> Self {
        self.args.push(arg);
        self
    }

    fn args<I>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = OsString>,
    {
        self.args.extend(args);
        self
    }

    fn display(&self) -> String {
        let env = self
            .env
            .iter()
            .map(|(key, value)| format!("{}={}", shell_quote(key), shell_quote(value)));
        let command =
            std::iter::once(shell_quote(&self.program)).chain(self.args.iter().map(shell_quote));
        env.chain(command).collect::<Vec<_>>().join(" ")
    }
}

fn parse_args(args: Vec<OsString>, config: &Config) -> Result<AppCommand, String> {
    let mut cursor = ArgsCursor::new(args);
    let Some(command) = cursor.next_string()? else {
        return Ok(AppCommand::Help);
    };

    match command.as_str() {
        "help" | "--help" | "-h" => Ok(AppCommand::Help),
        "check" => {
            cursor.finish()?;
            Ok(AppCommand::Check)
        }
        "steamcmd" => parse_steamcmd(cursor, config),
        "wine" => parse_wine(cursor),
        other => Err(format!("unknown command `{other}`")),
    }
}

fn parse_steamcmd(mut cursor: ArgsCursor, config: &Config) -> Result<AppCommand, String> {
    match cursor.next_string()?.as_deref() {
        Some("install") => {
            let app_id = cursor
                .next_string()?
                .ok_or_else(|| "steamcmd install requires an app id".to_string())?;
            let mut install_dir = config.default_library.join(&app_id);
            let mut dry_run = false;

            while let Some(arg) = cursor.next_string()? {
                match arg.as_str() {
                    "--dir" => {
                        install_dir = cursor
                            .next_path()?
                            .ok_or_else(|| "--dir requires a path".to_string())?;
                    }
                    "--dry-run" => dry_run = true,
                    other => return Err(format!("unknown steamcmd install option `{other}`")),
                }
            }

            Ok(AppCommand::SteamInstall {
                app_id,
                install_dir,
                dry_run,
            })
        }
        Some(other) => Err(format!("unknown steamcmd command `{other}`")),
        None => Err("steamcmd requires a subcommand".to_string()),
    }
}

fn parse_wine(mut cursor: ArgsCursor) -> Result<AppCommand, String> {
    match cursor.next_string()?.as_deref() {
        Some("run") => {
            let exe = cursor
                .next_path()?
                .ok_or_else(|| "wine run requires an executable path".to_string())?;
            let mut prefix = None;
            let mut dry_run = false;
            let mut args = Vec::new();

            while let Some(arg) = cursor.next_os() {
                match arg.to_str() {
                    Some("--prefix") => {
                        prefix = cursor
                            .next_path()?
                            .ok_or_else(|| "--prefix requires a path".to_string())?
                            .into();
                    }
                    Some("--dry-run") => dry_run = true,
                    _ => args.push(arg),
                }
            }

            Ok(AppCommand::WineRun {
                exe,
                args,
                prefix,
                dry_run,
            })
        }
        Some(other) => Err(format!("unknown wine command `{other}`")),
        None => Err("wine requires a subcommand".to_string()),
    }
}

fn check_environment(config: &Config) -> ExitCode {
    println!("wine: {}", shell_quote(&config.wine));
    println!("steamcmd: {}", shell_quote(&config.steamcmd));
    println!("library: {}", config.default_library.display());
    println!(
        "wineprefix: {}",
        env::var("WINEPREFIX").unwrap_or_else(|_| "(not set)".into())
    );
    ExitCode::SUCCESS
}

fn run_or_print(spec: CommandSpec, dry_run: bool) -> ExitCode {
    if dry_run {
        println!("{}", spec.display());
        return ExitCode::SUCCESS;
    }

    let mut command = Command::new(&spec.program);
    command.args(&spec.args);
    for (key, value) in &spec.env {
        command.env(key, value);
    }

    match command.status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(error) => {
            eprintln!("failed to run `{}`: {error}", shell_quote(&spec.program));
            ExitCode::FAILURE
        }
    }
}

fn shell_quote(value: &OsString) -> String {
    let text = value.to_string_lossy();
    if text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':' | '+'))
    {
        text.into_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

struct ArgsCursor {
    args: std::vec::IntoIter<OsString>,
}

impl ArgsCursor {
    fn new(args: Vec<OsString>) -> Self {
        Self {
            args: args.into_iter(),
        }
    }

    fn next_os(&mut self) -> Option<OsString> {
        self.args.next()
    }

    fn next_string(&mut self) -> Result<Option<String>, String> {
        self.next_os()
            .map(|arg| {
                arg.into_string()
                    .map_err(|_| "argument is not valid UTF-8".to_string())
            })
            .transpose()
    }

    fn next_path(&mut self) -> Result<Option<PathBuf>, String> {
        Ok(self.next_os().map(PathBuf::from))
    }

    fn finish(mut self) -> Result<(), String> {
        match self.next_string()? {
            Some(extra) => Err(format!("unexpected argument `{extra}`")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config {
            wine: "wine".into(),
            steamcmd: "steamcmd".into(),
            default_library: PathBuf::from("library"),
        }
    }

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_default_steam_install_directory() {
        let parsed = parse_args(
            args(&["steamcmd", "install", "1234", "--dry-run"]),
            &config(),
        );

        assert_eq!(
            parsed.unwrap(),
            AppCommand::SteamInstall {
                app_id: "1234".into(),
                install_dir: PathBuf::from("library/1234"),
                dry_run: true,
            }
        );
    }

    #[test]
    fn parses_wine_prefix_and_passthrough_args() {
        let parsed = parse_args(
            args(&[
                "wine",
                "run",
                "game.exe",
                "--prefix",
                "/tmp/prefix",
                "--fullscreen",
                "--dry-run",
            ]),
            &config(),
        );

        assert_eq!(
            parsed.unwrap(),
            AppCommand::WineRun {
                exe: PathBuf::from("game.exe"),
                args: vec![OsString::from("--fullscreen")],
                prefix: Some(PathBuf::from("/tmp/prefix")),
                dry_run: true,
            }
        );
    }

    #[test]
    fn quotes_commands_for_dry_run_output() {
        let spec = CommandSpec::new("wine path".into()).arg("game's.exe".into());

        assert_eq!(spec.display(), "'wine path' 'game'\\''s.exe'");
    }
}

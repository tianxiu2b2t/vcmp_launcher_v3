use std::{net::Ipv4Addr, path::PathBuf};

use vcmp_core::launch::LaunchConfig;

const USAGE: &str = "\
VCMP Launcher 1.0
Launches Vice City Multiplayer

Usage: vcmp_core --gta-exe <PATH> --dll-file <PATH> --username <NAME> --ip <IP> --port <PORT> [--password <PASSWORD>]

Options:
  -g, --gta-exe <PATH>       GTA Vice City executable path
  -d, --dll-file <PATH>      VCMP DLL file
  -u, --username <NAME>      Player name
  -i, --ip <IP>              Server IPv4 address
  -p, --port <PORT>          Server port
  -P, --password <PASSWORD>  Server password (optional)
  -h, --help                 Print help
  -V, --version              Print version";

struct Args {
    gta_exe: PathBuf,
    dll_file: PathBuf,
    username: String,
    ip: String,
    port: u16,
    password: Option<String>,
}

fn take_value(
    name: &str,
    inline: Option<String>,
    iter: &mut impl Iterator<Item = String>,
) -> Result<String, String> {
    match inline {
        Some(value) => Ok(value),
        None => iter
            .next()
            .ok_or_else(|| format!("missing value for '{name}'")),
    }
}

/// 手工解析命令行参数。
///
/// 不用 clap：clap 会通过 anstream/anstyle-query 引入 windows-sys 0.61，
/// 它静态链接的 combase.dll 在 Windows 7 上不存在。这个注入器只需要最基础的
/// 长/短参数解析，自己写可以完全避免那棵依赖树。
fn parse_args() -> Result<Option<Args>, String> {
    let mut gta_exe = None;
    let mut dll_file = None;
    let mut username = None;
    let mut ip = None;
    let mut port = None;
    let mut password = None;

    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with('-') => {
                (name.to_string(), Some(value.to_string()))
            }
            _ => (arg.clone(), None),
        };

        match name.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("VCMP Launcher 1.0");
                return Ok(None);
            }
            "-g" | "--gta-exe" => {
                gta_exe = Some(PathBuf::from(take_value(&name, inline, &mut iter)?))
            }
            "-d" | "--dll-file" => {
                dll_file = Some(PathBuf::from(take_value(&name, inline, &mut iter)?))
            }
            "-u" | "--username" => username = Some(take_value(&name, inline, &mut iter)?),
            "-i" | "--ip" => ip = Some(take_value(&name, inline, &mut iter)?),
            "-p" | "--port" => {
                let raw = take_value(&name, inline, &mut iter)?;
                port = Some(
                    raw.parse::<u16>()
                        .map_err(|e| format!("invalid port '{raw}': {e}"))?,
                );
            }
            "-P" | "--password" => password = Some(take_value(&name, inline, &mut iter)?),
            other => return Err(format!("unexpected argument '{other}'\n\n{USAGE}")),
        }
    }

    let missing = |name: &str| format!("missing required argument '{name}'");
    Ok(Some(Args {
        gta_exe: gta_exe.ok_or_else(|| missing("--gta-exe"))?,
        dll_file: dll_file.ok_or_else(|| missing("--dll-file"))?,
        username: username.ok_or_else(|| missing("--username"))?,
        ip: ip.ok_or_else(|| missing("--ip"))?,
        port: port.ok_or_else(|| missing("--port"))?,
        password,
    }))
}

fn main() {
    println!("VCMP Launcher v1.0");

    let args = match parse_args() {
        Ok(Some(args)) => args,
        Ok(None) => return,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };

    let ip_addr: Ipv4Addr = match args.ip.parse() {
        Ok(ip) => ip,
        Err(e) => {
            eprintln!("invalid ip: {}", e);
            std::process::exit(1);
        }
    };

    let mut config = LaunchConfig::new(
        args.gta_exe,
        args.dll_file,
        args.username,
        ip_addr,
        args.port,
    );

    if let Some(password) = args.password {
        config = config.with_password(password);
    }

    match vcmp_core::launch::launch_game(config) {
        Ok(res) => {
            println!("pid: {res}")
        }
        Err(e) => {
            eprintln!("Failed to launch game: {:?}", e);
            // 让启动器能靠退出码判断失败，而不是把 stderr 丢掉后当成功（INJ-03）。
            std::process::exit(1);
        }
    }
}

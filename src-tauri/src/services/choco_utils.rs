use std::io::{Write, BufRead};
use std::sync::OnceLock;
use std::time::SystemTime;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use tokio::sync::mpsc::Sender;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const LOG_FILE: &str = "codeprep_choco.log";
const GSUDO_PATH: &str = r"C:\ProgramData\codeprep\bin\gsudo.exe";
const GSUDO_EXE: &[u8] = include_bytes!("../../resources/gsudo.exe");

static GSUDO_EXTRACTED: OnceLock<()> = OnceLock::new();

/// 确保 gsudo.exe 已释放到目标目录（进程生命期内只执行一次）
pub fn init_gsudo() {
    GSUDO_EXTRACTED.get_or_init(|| {
        let _ = std::fs::create_dir_all(r"C:\ProgramData\codeprep\bin");
        if !std::path::Path::new(GSUDO_PATH).exists() {
            let _ = std::fs::write(GSUDO_PATH, GSUDO_EXE);
        }
    });
}

/// 确保 gsudo 已释放，返回路径
pub fn ensure_gsudo() -> &'static str {
    init_gsudo();
    GSUDO_PATH
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn ts() -> String {
    let d = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let total = d.as_secs();
    let days = total / 86400;
    let rem = total % 86400;
    let h = rem / 3600;
    let m = (rem / 60) % 60;
    let s = rem % 60;

    let mut y = 1970i64;
    let mut left = days as i64;
    loop {
        let dim = if is_leap(y) { 366 } else { 365 };
        if left < dim { break; }
        left -= dim;
        y += 1;
    }

    const MD: [i64; 12] = [31,28,31,30,31,30,31,31,30,31,30,31];
    const MDL: [i64; 12] = [31,29,31,30,31,30,31,31,30,31,30,31];
    let md = if is_leap(y) { &MDL } else { &MD };

    let mut mo = 0usize;
    while mo < 12 && left >= md[mo] { left -= md[mo]; mo += 1; }
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mo + 1, left + 1, h, m, s)
}

fn append_log(msg: &str) {
    let path = std::env::temp_dir().join(LOG_FILE);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    if let Ok(mut f) = std::fs::File::create(&path) {
        let _ = writeln!(f, "[{}] {}", ts(), msg);
        let _ = write!(f, "{}", old);
    }
}

/// 创建 choco 命令，自动定位 choco.exe 并禁止创建控制台窗口
fn choco_cmd() -> std::process::Command {
    let base = std::env::var("ChocolateyInstall")
        .unwrap_or_else(|_| r"C:\ProgramData\chocolatey".to_string());
    let bin_dir = format!(r"{}\bin", base);
    let exe = format!(r"{}\choco.exe", bin_dir);
    let use_full = std::path::Path::new(&exe).exists();

    if use_full {
        append_log(&format!("CHOC CMD exe={}", exe));
    } else {
        let current_path = std::env::var("PATH").unwrap_or_default();
        let path_short = if current_path.len() > 200 { format!("{}...", &current_path[..200]) } else { current_path.clone() };
        append_log(&format!("CHOC CMD exe=choco(PATH) bin={} PATH={}", bin_dir, path_short));
    }

    let mut cmd = std::process::Command::new(if use_full { &exe } else { "choco" });
    if !use_full {
        let current_path = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{};{}", bin_dir, current_path));
    }
    cmd.env("chocolateyAcceptLicense", "true");
    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// 创建 gsudo 提权版 choco 命令
fn gsudo_choco_cmd() -> std::process::Command {
    let base = std::env::var("ChocolateyInstall")
        .unwrap_or_else(|_| r"C:\ProgramData\chocolatey".to_string());
    let bin_dir = format!(r"{}\bin", base);
    let exe = format!(r"{}\choco.exe", bin_dir);
    let use_full = std::path::Path::new(&exe).exists();

    let choco_cmd = if use_full { &exe } else { "choco" };
    append_log(&format!("GSUDO CMD {} {}", GSUDO_PATH, choco_cmd));

    let mut cmd = std::process::Command::new(GSUDO_PATH);
    cmd.arg(choco_cmd);
    if !use_full {
        let current_path = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{};{}", bin_dir, current_path));
    }
    cmd.env("chocolateyAcceptLicense", "true");
    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// 判断 choco 子命令是否需要管理员权限
fn needs_admin(first_arg: &str) -> bool {
    matches!(first_arg, "install" | "uninstall" | "upgrade" | "source")
}

/// 执行 choco 命令：
/// - install / uninstall / upgrade / source → 通过 gsudo 提权
/// - 其他（--version / list / search / info）→ 直接执行
pub async fn run_choco(args: &[&str]) -> Result<std::process::Output, String> {
    let admin = args.first().map_or(false, |a| needs_admin(a));

    if admin {
        init_gsudo();
    }

    let args_owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();

    append_log(&format!("RUN{}+args={}", if admin { " (gsudo)" } else { "" }, args.join(" ")));

    let result = tokio::task::spawn_blocking(move || {
        let mut cmd: std::process::Command = if admin { gsudo_choco_cmd() } else { choco_cmd() };
        cmd.args(&args_owned);

        let mut child = cmd.spawn().map_err(|e| format!("启动 choco 失败: {}", e))?;

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"y\n");
            let _ = stdin.flush();
        }

        child.wait_with_output().map_err(|e| format!("等待 choco 完成失败: {}", e))
    })
    .await
    .map_err(|e| format!("choco 执行协程失败: {}", e))?;

    match &result {
        Ok(output) => {
            let out = String::from_utf8_lossy(&output.stdout);
            let err = String::from_utf8_lossy(&output.stderr);
            let out_short = if out.len() > 200 { format!("{}...", &out[..200]) } else { out.to_string() };
            let err_short = if err.len() > 200 { format!("{}...", &err[..200]) } else { err.to_string() };
            append_log(&format!("EXIT={} OUT=\"{}\" ERR=\"{}\"", output.status.code().unwrap_or(-1), out_short.trim(), err_short.trim()));
        }
        Err(e) => {
            append_log(&format!("ERR={}", e));
        }
    }

    result
}

/// 执行 choco 命令并流式输出日志（实时逐行发送到 channel）
pub async fn run_choco_stream(args: &[&str], log_tx: Sender<String>) -> Result<(), String> {
    let admin = args.first().map_or(false, |a| needs_admin(a));

    if admin {
        init_gsudo();
    }

    let args_owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();

    append_log(&format!("STREAM{}+args={}", if admin { " (gsudo)" } else { "" }, args.join(" ")));

    tokio::task::spawn_blocking(move || {
        let mut cmd: std::process::Command = if admin { gsudo_choco_cmd() } else { choco_cmd() };
        cmd.args(&args_owned);

        let mut child = cmd.spawn().map_err(|e| format!("启动 choco 失败: {}", e))?;

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"y\n");
            let _ = stdin.flush();
        }

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let tx_err = log_tx.clone();

        let stdout_handle = std::thread::spawn(move || {
            if let Some(out) = stdout {
                let reader = std::io::BufReader::new(out);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        let _ = log_tx.blocking_send(line);
                    }
                }
            }
        });

        let stderr_handle = std::thread::spawn(move || {
            if let Some(err) = stderr {
                let reader = std::io::BufReader::new(err);
                for line in reader.lines() {
                    if let Ok(line) = line {
                        let _ = tx_err.blocking_send(format!("ERROR: {}", line));
                    }
                }
            }
        });

        let _ = stdout_handle.join();
        let _ = stderr_handle.join();

        let status = child.wait().map_err(|e| format!("等待 choco 完成失败: {}", e))?;

        append_log(&format!("STREAM EXIT={}", status.code().unwrap_or(-1)));

        if status.success() {
            Ok(())
        } else {
            Err(format!("choco 命令失败 (exit code: {})", status.code().unwrap_or(-1)))
        }
    })
    .await
    .map_err(|e| format!("choco 流式执行协程失败: {}", e))?
}

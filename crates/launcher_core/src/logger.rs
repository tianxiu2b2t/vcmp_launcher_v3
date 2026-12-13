use std::sync::OnceLock;
use tracing::Level;
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{
    fmt::{self, writer::MakeWriterExt},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

static LOG_FILE_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct LoggerConfig {
    pub level: Level,
    pub file_log: bool,
    /// release 默认关闭 stdout，避免从控制台启动时弹出/占用日志窗口。
    pub console: bool,
    pub filename_suffix: String,
    pub logs_dir: String,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self {
            level: Level::INFO,
            file_log: false,
            console: cfg!(debug_assertions),
            filename_suffix: "".to_string(),
            // 跟 config/db 一起放在 exe 同目录的 .vcmp/logs 下。
            logs_dir: crate::constant::ROOT.join("logs").to_string_lossy().to_string(),
        }
    }
}

impl LoggerConfig {
    pub fn with_level(self, level: Level) -> Self {
        Self { level, ..self }
    }

    pub fn with_file_log(self, file_log: bool) -> Self {
        Self { file_log, ..self }
    }

    pub fn with_console(self, console: bool) -> Self {
        Self { console, ..self }
    }

    pub fn with_filename_suffix(self, filename_suffix: &str) -> Self {
        Self {
            filename_suffix: filename_suffix.to_string(),
            ..self
        }
    }

    pub fn with_logs_dir(self, logs_dir: &str) -> Self {
        Self {
            logs_dir: logs_dir.to_string(),
            ..self
        }
    }
}

pub fn init(cfg: LoggerConfig) {
    let stdio = std::io::stdout.with_max_level(cfg.level);

    let stdout_layer = cfg.console.then(|| {
        fmt::layer()
            .with_writer(stdio)
            .with_line_number(true)
            .with_thread_ids(true)
    });

    // 初始化
    let registry = tracing_subscriber::registry().with(stdout_layer);

    if cfg.file_log {
        // 创建按天轮换的文件 appender
        std::fs::create_dir_all(&cfg.logs_dir).ok();
        let file_appender = {
            // RollingFileAppender 自己会拼 `<date>.<suffix>`，suffix 不要再带前导点，
            // 否则会得到 `2026-12-13..log` 这种双点文件名。
            let suffix = cfg.filename_suffix.trim_start_matches('.');
            let suffix = if suffix.is_empty() { "log" } else { suffix };

            RollingFileAppender::builder()
                .filename_suffix(suffix)
                .rotation(Rotation::DAILY)
                .build(cfg.logs_dir.as_str())
                .expect("Failed to build log file writer.")
        };
        let (non_blocking_file, guard) = tracing_appender::non_blocking(file_appender);

        let _ = LOG_FILE_GUARD.set(guard);
        let file = non_blocking_file.with_max_level(cfg.level);
        let file_layer = fmt::layer().with_writer(file).with_ansi(false);
        registry.with(file_layer).init();
    } else {
        registry.init();
    }
}

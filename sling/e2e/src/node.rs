// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! The node as a child process.

use anyhow::{Context, Result, ensure};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant},
};

/// The node logs this once a stop signal ends it with status 0. A signal
/// before it takes the default action, so the test waits for it.
pub const LISTENING: &str = "Listening for stop signals";

/// The one WARN line the test lets through. It is about where the test put
/// the node, not about the node: on Linux the node warns at every start
/// that its data directory is not on XFS, and a temporary directory is not.
const NOT_ON_XFS: &str = "production expects XFS";

/// The log lines an operator would have to read: every WARN and ERROR line
/// but the one above.
pub fn loud(log: &str) -> impl Iterator<Item = &str> {
    log.lines()
        .filter(|line| line.contains(" ERROR ") || line.contains(" WARN "))
        .filter(|line| !line.contains(NOT_ON_XFS))
}

/// How to start the node: what an operator sets.
pub struct NodeConfig {
    pub binary: PathBuf,
    pub template: PathBuf,
    pub app: String,
    pub endpoint: String,
    pub chain_id: u64,
    /// The signer's key, 0x-prefixed hex. It goes through the environment,
    /// as the node's README asks.
    pub private_key: String,
    pub data_dir: PathBuf,
    pub log: PathBuf,
    pub polling_interval_seconds: u64,
    pub snapshot_gap_inputs: u64,
}

/// The node's binary: `CARTESI_SLING_NODE_BIN` if set, otherwise the debug
/// build of this workspace. CI points the variable at a release build.
pub fn node_binary() -> Result<PathBuf> {
    let binary = match std::env::var_os("CARTESI_SLING_NODE_BIN") {
        Some(path) => PathBuf::from(path),
        None => {
            let target = std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| workspace_root().join("target"));
            target.join("debug").join("cartesi-sling-node")
        }
    };
    ensure!(
        binary.is_file(),
        "{} is not there: build the node (`cargo build -p cartesi-sling-node`) \
         or set CARTESI_SLING_NODE_BIN",
        binary.display()
    );
    Ok(binary)
}

/// The repository root: this crate is `sling/e2e`.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sling/e2e is two levels below the repository root")
        .to_path_buf()
}

pub struct Node {
    child: Option<Child>,
    config: NodeConfig,
}

impl Node {
    /// Starts the node and waits until it listens for stop signals.
    pub fn start(config: NodeConfig) -> Result<Self> {
        let mut node = Self {
            child: None,
            config,
        };
        node.spawn()?;
        Ok(node)
    }

    fn spawn(&mut self) -> Result<()> {
        ensure!(self.child.is_none(), "the node is already running");
        let config = &self.config;
        let listening = count(&config.log, LISTENING);
        let out = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&config.log)?;
        let child = Command::new(&config.binary)
            .env("CARTESI_SLING_TEMPLATE_PATH", &config.template)
            .env("CARTESI_SLING_APP_ADDRESS", &config.app)
            .env("CARTESI_SLING_DATA_DIR", &config.data_dir)
            .env("CARTESI_SLING_AUTH_PRIVATE_KEY", &config.private_key)
            // The node's own default level, whatever the caller exports.
            .env_remove("RUST_LOG")
            .args([
                "--polling-interval",
                &config.polling_interval_seconds.to_string(),
            ])
            .args([
                "--snapshot-gap-inputs",
                &config.snapshot_gap_inputs.to_string(),
            ])
            .args(["--blockchain-http-endpoint", &config.endpoint])
            .args(["--blockchain-id", &config.chain_id.to_string()])
            .arg("pk")
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(out)
            .spawn()
            .with_context(|| format!("starting {}", config.binary.display()))?;
        self.child = Some(child);

        let deadline = Instant::now() + Duration::from_secs(60);
        while count(&self.config.log, LISTENING) <= listening {
            self.check()?;
            // Before that line the node copies its template and rebuilds
            // the copy's hash tree on every processor: under a second on a
            // free machine, the whole minute on a starved one.
            ensure!(
                Instant::now() < deadline,
                "the node did not log `{LISTENING}` within a minute; its log ends:\n{}",
                tail(&self.log(), 12)
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }

    /// Starts the node again over the same data directory.
    pub fn restart(&mut self) -> Result<()> {
        self.spawn()
    }

    /// Fails on what an operator would see: the process gone, or a line of
    /// its log that [`loud`] keeps. Called before every block, so a failure
    /// is reported when it happens and in the node's own words.
    pub fn check(&mut self) -> Result<()> {
        let text = self.log();
        if let Some(child) = self.child.as_mut()
            && let Some(status) = child.try_wait()?
        {
            self.child = None;
            anyhow::bail!("the node exited by itself: {status}\n{}", tail(&text, 12));
        }
        if let Some(line) = loud(&text).next() {
            let short: String = line.chars().take(600).collect();
            anyhow::bail!("the node's log has a line an operator must read:\n{short}");
        }
        Ok(())
    }

    /// Sends the signal and returns the exit status, waited for at most
    /// `limit`.
    pub fn stop(&mut self, signal: i32, limit: Duration) -> Result<ExitStatus> {
        let child = self.child.as_mut().context("the node is not running")?;
        let pid = i32::try_from(child.id()).context("the node's pid")?;
        // SAFETY: kill(2) on the pid of a child this process has not reaped.
        ensure!(
            unsafe { libc::kill(pid, signal) } == 0,
            "kill({pid}, {signal}): {}",
            std::io::Error::last_os_error()
        );
        let deadline = Instant::now() + limit;
        loop {
            if let Some(status) = child.try_wait()? {
                self.child = None;
                return Ok(status);
            }
            ensure!(
                Instant::now() < deadline,
                "the node is still alive {limit:?} after signal {signal}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(&self.config.log).unwrap_or_default()
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn count(log: &Path, needle: &str) -> usize {
    std::fs::read_to_string(log)
        .map(|text| text.matches(needle).count())
        .unwrap_or(0)
}

/// The last `lines` lines of a log.
pub fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

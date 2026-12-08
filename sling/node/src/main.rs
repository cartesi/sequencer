// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

// The layout of the `#[tokio::main]` future overflows rustc's default query
// depth on this workspace's dependency lines.
#![recursion_limit = "256"]

use cartesi_sling_node::{args::NodeConfig, fatal, run};

use env_logger::Env;
use log::{error, info};
use std::io::Write;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    // A panic in any thread reaches the log as an ERROR record when it
    // happens; the default hook still prints it, with any backtrace. One
    // line, so a line-oriented pipeline keeps the message with its level.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        error!("{}", info.to_string().replace('\n', " | "));
        default_hook(info);
    }));
    // The release workflow sets the tag when it builds the node
    // (.github/workflows/release.yml); the Cargo version names no release.
    let release = match option_env!("CARTESI_SLING_RELEASE") {
        Some(tag) if !tag.is_empty() => tag,
        _ => "unreleased build",
    };
    info!(
        "Hello from the sling node ({release}, Cartesi Machine {}, MARCHID {})",
        cartesi_machine::format_emulator_version(cartesi_machine::Machine::version()),
        cartesi_machine::cartesi_machine_sys::CM_MARCHID,
    );

    let result = async {
        let config = NodeConfig::setup().await?;
        info!("Running with config: {config}");
        run(config).await
    }
    .await;
    let code = match result {
        Ok(()) => 0,
        Err(e) => {
            error!("{e:#}");
            fatal::exit_code(&e)
        }
    };

    // The workers are still running, the runner possibly inside the
    // emulator: dropping the runtime would wait on the runner's blocking
    // thread forever, and std::process::exit would run C++ and OpenMP
    // teardown under running threads. So the process ends as SIGKILL
    // would, which the node survives by design.
    log::logger().flush();
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    unsafe { libc::_exit(code.into()) }
}

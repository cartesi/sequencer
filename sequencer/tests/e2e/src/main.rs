// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

use libtest_mimic::{Arguments, Trial};
use rollups_e2e::run_trial;
use rollups_harness::ManagedSequencer;

fn main() {
    let mut args = Arguments::from_args();
    // One scenario at a time unless `--test-threads` asks for more. That is
    // how CI runs them. Side by side they have only been run on a laptop
    // (the comment over `test-rollups-e2e` in the root justfile).
    if args.test_threads.is_none() {
        args.test_threads = Some(1);
    }

    let trials: Vec<Trial> = rollups_e2e::test_cases::test_cases()
        .into_iter()
        .map(|scenario| {
            Trial::test(scenario.name, move || {
                let spawn_config = scenario.spawn_config();
                run_trial(scenario.name, || async move {
                    let mut runtime = ManagedSequencer::spawn(spawn_config).await?;
                    let scenario_result = (scenario.run)(&mut runtime).await;
                    // Post-test schema invariants: assert the DB's structural
                    // invariants only if the scenario succeeded — otherwise
                    // we'd mask the original failure with downstream
                    // weirdness. Checks the partial unique index, nonce
                    // contiguity, and FK validity directly against the DB
                    // file.
                    let invariant_result = if scenario_result.is_ok() {
                        runtime.assert_schema_invariants()
                    } else {
                        Ok(())
                    };
                    let shutdown_result = runtime.shutdown().await;
                    shutdown_result?;
                    invariant_result?;
                    scenario_result
                })
            })
        })
        .collect();

    libtest_mimic::run(&args, trials).exit();
}

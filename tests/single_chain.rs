// Copyright (c) Zefchain Labs, Inc.
// SPDX-License-Identifier: Apache-2.0

//! Integration testing for the my_counter application.

#![cfg(not(target_arch = "wasm32"))]

use my_counter::Operation;
use linera_sdk::test::{QueryOutcome, TestValidator};

/// Tests setting and incrementing a counter
///
/// Creates the application on a `chain`, initializing it with 10, then increments 5 times.
/// Each increment increases the value by 1, so final value should be 15.
#[tokio::test(flavor = "multi_thread")]
async fn single_chain_test() {
    let (validator, module_id) =
        TestValidator::with_current_module::<my_counter::MyCounterAbi, (), u64>().await;
    let mut chain = validator.new_chain().await;

    let initial_state = 10u64;
    let application_id = chain
        .create_application(module_id, (), initial_state, vec![])
        .await;

    // Increment 5 times, each time increases by 1
    let increment_count = 5u64;
    chain
        .add_block(|block| {
            for _ in 0..increment_count {
                block.with_operation(application_id, Operation::Increment);
            }
        })
        .await;

    let final_value = initial_state + increment_count;
    let QueryOutcome { response, .. } =
        chain.graphql_query(application_id, "query { value }").await;
    let state_value = response["value"].as_u64().expect("Failed to get the u64");

    assert_eq!(state_value, final_value);
}

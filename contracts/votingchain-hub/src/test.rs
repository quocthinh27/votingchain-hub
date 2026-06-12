#![cfg(test)]

use super::*;
use soroban_sdk::Env;

#[test]
fn test_voting_contract() {
    let env = Env::default();

    VotingContract::initialize(env.clone());

    VotingContract::vote_a(env.clone());
    VotingContract::vote_a(env.clone());
    VotingContract::vote_b(env.clone());

    let (a, b) = VotingContract::get_results(env.clone());

    assert_eq!(a, 2);
    assert_eq!(b, 1);
}

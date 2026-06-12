#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, Symbol};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    CandidateA,
    CandidateB,
}

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {
    // Khởi tạo số phiếu ban đầu
    pub fn initialize(env: Env) {
        env.storage().instance().set(&DataKey::CandidateA, &0u32);
        env.storage().instance().set(&DataKey::CandidateB, &0u32);
    }

    // Bỏ phiếu cho ứng viên A
    pub fn vote_a(env: Env) {
        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateA)
            .unwrap_or(0);

        env.storage()
            .instance()
            .set(&DataKey::CandidateA, &(count + 1));
    }

    // Bỏ phiếu cho ứng viên B
    pub fn vote_b(env: Env) {
        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateB)
            .unwrap_or(0);

        env.storage()
            .instance()
            .set(&DataKey::CandidateB, &(count + 1));
    }

    // Xem kết quả
    pub fn get_results(env: Env) -> (u32, u32) {
        let a: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateA)
            .unwrap_or(0);

        let b: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateB)
            .unwrap_or(0);

        (a, b)
    }

    // Xác định người thắng
    pub fn winner(env: Env) -> Symbol {
        let a: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateA)
            .unwrap_or(0);

        let b: u32 = env
            .storage()
            .instance()
            .get(&DataKey::CandidateB)
            .unwrap_or(0);

        if a > b {
            symbol_short!("A")
        } else if b > a {
            symbol_short!("B")
        } else {
            symbol_short!("TIE")
        }
    }
}
#[cfg(test)]
mod test;
#![no_std]

use soroban_sdk::{contract, contractevent, contractimpl, contracttype, token::Client as TokenClient, Address, BytesN, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    pub borrower: Address,
    pub lender: Address,
    pub asset: Address,
    pub principal: i128,
    pub total_due: i128,
    pub repaid: i128,
    pub term_weeks: u32,
    pub purpose_hash: BytesN<32>,
    pub status: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Loan(BytesN<32>),
    Credit(Address),
    Nullifier(BytesN<32>),
}

#[contractevent(topics = ["loan_requested"])]
pub struct LoanRequested {
    pub loan_id: BytesN<32>,
    pub borrower: Address,
    pub principal: i128,
}

#[contractevent(topics = ["repayment_recorded"])]
pub struct RepaymentRecorded {
    pub loan_id: BytesN<32>,
    pub amount: i128,
    pub total_repaid: i128,
}

#[contract]
pub struct MicroloanEscrow;

#[contractimpl]
impl MicroloanEscrow {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn create_loan_request(env: Env, borrower: Address, loan_id: BytesN<32>, lender: Address, asset: Address, principal: i128, total_due: i128, term_weeks: u32, purpose_hash: BytesN<32>) -> Loan {
        borrower.require_auth();
        if principal <= 0 || total_due < principal || term_weeks == 0 {
            panic!("invalid loan")
        }
        let loan = Loan { borrower: borrower.clone(), lender, asset, principal, total_due, repaid: 0, term_weeks, purpose_hash, status: 1 };
        env.storage().persistent().set(&DataKey::Loan(loan_id.clone()), &loan);
        LoanRequested { loan_id, borrower, principal }.publish(&env);
        loan
    }

    pub fn fund_loan(env: Env, lender: Address, loan_id: BytesN<32>) -> Loan {
        lender.require_auth();
        let mut loan: Loan = env.storage().persistent().get(&DataKey::Loan(loan_id.clone())).unwrap();
        if loan.status != 1 {
            panic!("not fundable")
        }
        let token = TokenClient::new(&env, &loan.asset);
        token.transfer(&lender, &env.current_contract_address(), &loan.principal);
        loan.status = 2;
        env.storage().persistent().set(&DataKey::Loan(loan_id), &loan);
        loan
    }

    pub fn disburse_principal(env: Env, admin: Address, loan_id: BytesN<32>) -> Loan {
        admin.require_auth();
        let mut loan: Loan = env.storage().persistent().get(&DataKey::Loan(loan_id.clone())).unwrap();
        if loan.status != 2 {
            panic!("not disbursable")
        }
        let token = TokenClient::new(&env, &loan.asset);
        token.transfer(&env.current_contract_address(), &loan.borrower, &loan.principal);
        loan.status = 3;
        env.storage().persistent().set(&DataKey::Loan(loan_id), &loan);
        loan
    }

    pub fn record_repayment(env: Env, borrower: Address, loan_id: BytesN<32>, amount: i128) -> Loan {
        borrower.require_auth();
        let mut loan: Loan = env.storage().persistent().get(&DataKey::Loan(loan_id.clone())).unwrap();
        if amount <= 0 || loan.repaid + amount > loan.total_due {
            panic!("invalid repayment")
        }
        let token = TokenClient::new(&env, &loan.asset);
        token.transfer(&borrower, &loan.lender, &amount);
        loan.repaid += amount;
        if loan.repaid == loan.total_due {
            loan.status = 4;
            let score: u32 = env.storage().persistent().get(&DataKey::Credit(loan.borrower.clone())).unwrap_or(0);
            env.storage().persistent().set(&DataKey::Credit(loan.borrower.clone()), &(score + 1));
        }
        env.storage().persistent().set(&DataKey::Loan(loan_id.clone()), &loan);
        RepaymentRecorded { loan_id, amount, total_repaid: loan.repaid }.publish(&env);
        loan
    }

    pub fn get_loan(env: Env, loan_id: BytesN<32>) -> Option<Loan> {
        env.storage().persistent().get(&DataKey::Loan(loan_id))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn creates_loan_request() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let borrower = Address::generate(&env);
        let lender = Address::generate(&env);
        let asset = Address::generate(&env);
        let loan_id = BytesN::from_array(&env, &[8; 32]);
        let hash = BytesN::from_array(&env, &[9; 32]);
        let contract_id = env.register(MicroloanEscrow, (&admin,));
        let client = MicroloanEscrowClient::new(&env, &contract_id);
        let loan = client.create_loan_request(&borrower, &loan_id, &lender, &asset, &18000, &20160, &12, &hash);
        assert_eq!(loan.status, 1);
    }
}

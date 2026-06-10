use crate::domain::economy::{Account, AccountId, LedgerTransaction, Money};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LedgerError {
    AccountNotFound(AccountId),
    NonPositiveAmount(Money),
    InsufficientFunds {
        account: AccountId,
        available: Money,
        required: Money,
    },
}

pub fn apply_transaction(
    accounts: &mut [Account],
    ledger: &mut Vec<LedgerTransaction>,
    transaction: LedgerTransaction,
) -> Result<(), LedgerError> {
    if transaction.amount.0 <= 0 {
        return Err(LedgerError::NonPositiveAmount(transaction.amount));
    }

    let from = account_index(accounts, transaction.from)?;
    let to = account_index(accounts, transaction.to)?;

    if accounts[from].balance < transaction.amount {
        return Err(LedgerError::InsufficientFunds {
            account: transaction.from,
            available: accounts[from].balance,
            required: transaction.amount,
        });
    }

    accounts[from].balance.0 -= transaction.amount.0;
    accounts[to].balance.0 += transaction.amount.0;
    ledger.push(transaction);
    Ok(())
}

fn account_index(accounts: &[Account], id: AccountId) -> Result<usize, LedgerError> {
    accounts
        .iter()
        .position(|account| account.id == id)
        .ok_or(LedgerError::AccountNotFound(id))
}

#[cfg(test)]
mod tests;

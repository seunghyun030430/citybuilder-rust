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
mod tests {
    use super::*;
    use crate::domain::economy::{EconomicEntityId, LedgerReason};
    use crate::domain::population::HouseholdId;

    #[test]
    fn transfer_updates_both_accounts_and_records_ledger() {
        let mut accounts = vec![
            Account::new(
                AccountId(0),
                EconomicEntityId::Household(HouseholdId(0)),
                Money(1_000),
            ),
            Account::new(
                AccountId(1),
                EconomicEntityId::Household(HouseholdId(1)),
                Money(100),
            ),
        ];
        let mut ledger = Vec::new();

        apply_transaction(
            &mut accounts,
            &mut ledger,
            LedgerTransaction::new(
                3,
                AccountId(0),
                AccountId(1),
                Money(250),
                LedgerReason::Rent,
            ),
        )
        .expect("transaction applies");

        assert_eq!(accounts[0].balance, Money(750));
        assert_eq!(accounts[1].balance, Money(350));
        assert_eq!(ledger.len(), 1);
    }
}

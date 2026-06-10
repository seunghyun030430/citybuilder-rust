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

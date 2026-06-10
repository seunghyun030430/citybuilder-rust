use crate::domain::population::{HouseholdId, HouseholdMemberId, PersonId};
use crate::packets::{EconomyPacket, SimulationPacket};
use packet::{Packet, Priority};
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub i64);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct AccountId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct CompanyId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct EmploymentId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum EconomicEntityId {
    Household(HouseholdId),
    Company(CompanyId),
    Government(crate::domain::government::GovernmentId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub owner: EconomicEntityId,
    pub balance: Money,
}

impl Account {
    pub fn new(id: AccountId, owner: EconomicEntityId, balance: Money) -> Self {
        Self { id, owner, balance }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LedgerReason {
    Wage,
    Rent,
    ConsumerPurchase,
    BusinessPurchase,
    OperatingExpense,
    OwnerContribution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerTransaction {
    pub tick: Tick,
    pub from: AccountId,
    pub to: AccountId,
    pub amount: Money,
    pub reason: LedgerReason,
}

impl LedgerTransaction {
    pub fn new(
        tick: Tick,
        from: AccountId,
        to: AccountId,
        amount: Money,
        reason: LedgerReason,
    ) -> Self {
        Self {
            tick,
            from,
            to,
            amount,
            reason,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CompanyTaxTreatment {
    Corporate,
    PassThrough,
    Exempt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Company {
    pub id: CompanyId,
    pub name: String,
    pub account: AccountId,
    pub tax_treatment: CompanyTaxTreatment,
    pub employees: Vec<EmploymentId>,
    pub leases: Vec<crate::domain::land_use::LeaseId>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum EmploymentWorker {
    Person(PersonId),
    HouseholdMember(HouseholdMemberId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Employment {
    pub id: EmploymentId,
    pub worker: EmploymentWorker,
    pub company: CompanyId,
    pub wage_per_period: Money,
}

impl Employment {
    pub fn pay_wage_due(&self, tick: Tick) -> Packet<SimulationPacket> {
        Packet::new(
            tick,
            tick,
            Priority::Normal,
            SimulationPacket::Economy(EconomyPacket::PayWageDue {
                employment: self.id,
            }),
        )
    }
}

pub trait LegalEntity {
    fn entity_id(&self) -> EconomicEntityId;
    fn legal_name(&self) -> &str;
}

pub trait AccountHolder: LegalEntity {
    fn account_id(&self) -> AccountId;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn employment_builds_wage_due_message() {
        let employment = Employment {
            id: EmploymentId(9),
            worker: EmploymentWorker::Person(PersonId(2)),
            company: CompanyId(3),
            wage_per_period: Money(120),
        };

        let packet = employment.pay_wage_due(5);

        assert!(matches!(
            packet.payload,
            SimulationPacket::Economy(EconomyPacket::PayWageDue {
                employment: EmploymentId(9)
            })
        ));
    }
}

use crate::domain::economy::{AccountHolder, AccountId, EconomicEntityId, LegalEntity};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GovernmentId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Government {
    pub id: GovernmentId,
    pub name: String,
    pub revenue_account: AccountId,
}

impl LegalEntity for Government {
    fn entity_id(&self) -> EconomicEntityId {
        EconomicEntityId::Government(self.id)
    }

    fn legal_name(&self) -> &str {
        &self.name
    }
}

impl AccountHolder for Government {
    fn account_id(&self) -> AccountId {
        self.revenue_account
    }
}

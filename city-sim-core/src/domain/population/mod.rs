use crate::domain::economy::{
    AccountHolder, AccountId, EconomicEntityId, EmploymentId, LegalEntity,
};
use crate::domain::land_use::{LeaseId, PlaceId};
use crate::domain::mobility::Location;
use crate::packets::{NavigationPacket, NavigationQuery, SimulationPacket};
use packet::{Packet, Priority};
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PersonId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct HouseholdId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct HouseholdMemberId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TaxFilingUnitId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonIntent {
    Idle,
    WaitingForNavigation {
        destination: PlaceId,
    },
    Commuting {
        destination: PlaceId,
        eta_seconds: u32,
    },
}

#[derive(Debug, Clone)]
pub struct ApplicationMailbox {
    pub navigation: Vec<NavigationPacket>,
}

impl ApplicationMailbox {
    pub fn new() -> Self {
        Self {
            navigation: Vec::new(),
        }
    }
}

impl Default for ApplicationMailbox {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
    pub household: Option<HouseholdId>,
    pub home: PlaceId,
    pub work: PlaceId,
    pub location: Location,
    pub intent: PersonIntent,
    pub applications: ApplicationMailbox,
}

impl Person {
    pub fn new(id: PersonId, name: impl Into<String>, home: PlaceId, work: PlaceId) -> Self {
        Self {
            id,
            name: name.into(),
            household: None,
            home,
            work,
            location: Location::AtPlace(home),
            intent: PersonIntent::Idle,
            applications: ApplicationMailbox::new(),
        }
    }

    pub fn with_household(mut self, household: HouseholdId) -> Self {
        self.household = Some(household);
        self
    }

    pub fn ask_navigation(
        &self,
        tick: Tick,
        origin: PlaceId,
        destination: PlaceId,
    ) -> Packet<SimulationPacket> {
        Packet::new(
            tick,
            tick,
            Priority::Normal,
            SimulationPacket::NavigationQuery(NavigationQuery {
                requester: self.id,
                origin,
                destination,
            }),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HouseholdMember {
    pub id: HouseholdMemberId,
    pub person: PersonId,
    pub filing_unit: TaxFilingUnitId,
    pub employment: Option<EmploymentId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Household {
    pub id: HouseholdId,
    pub name: String,
    pub account: AccountId,
    pub members: Vec<HouseholdMemberId>,
    pub home_lease: Option<LeaseId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxFilingUnit {
    pub id: TaxFilingUnitId,
    pub members: Vec<HouseholdMemberId>,
    pub payer_account: AccountId,
}

impl LegalEntity for Household {
    fn entity_id(&self) -> EconomicEntityId {
        EconomicEntityId::Household(self.id)
    }

    fn legal_name(&self) -> &str {
        &self.name
    }
}

impl AccountHolder for Household {
    fn account_id(&self) -> AccountId {
        self.account
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_builds_navigation_message_without_mutating_world() {
        let person = Person::new(PersonId(7), "Min", PlaceId(1), PlaceId(2));

        let packet = person.ask_navigation(11, PlaceId(1), PlaceId(2));

        assert_eq!(packet.created_at, 11);
        assert_eq!(packet.deliver_at, 11);
        assert!(matches!(
            packet.payload,
            SimulationPacket::NavigationQuery(NavigationQuery {
                requester: PersonId(7),
                origin: PlaceId(1),
                destination: PlaceId(2),
            })
        ));
    }
}

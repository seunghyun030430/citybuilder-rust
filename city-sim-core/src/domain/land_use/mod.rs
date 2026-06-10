use crate::domain::economy::{EconomicEntityId, Money};
use crate::domain::mobility::{MapPosition, RoadNodeId};
use crate::packets::{EconomyPacket, SimulationPacket};
use packet::{Packet, Priority};
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PlaceId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct BuildingId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct BuildingUnitId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct LeaseId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PlaceKind {
    Home,
    Work,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub id: PlaceId,
    pub name: String,
    pub kind: PlaceKind,
    pub traffic_cell: u16,
    pub road_node: RoadNodeId,
    pub offset: MapPosition,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ZoneKind {
    Residential,
    Commercial,
    Industrial,
    Office,
    Civic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    pub id: BuildingId,
    pub name: String,
    pub owner: EconomicEntityId,
    pub assessed_value: Money,
    pub units: Vec<BuildingUnitId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingUnit {
    pub id: BuildingUnitId,
    pub building: BuildingId,
    pub zone: ZoneKind,
    pub lease: Option<LeaseId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub id: LeaseId,
    pub unit: BuildingUnitId,
    pub tenant: EconomicEntityId,
    pub landlord: EconomicEntityId,
    pub rent_per_period: Money,
}

impl Lease {
    pub fn pay_rent_due(&self, tick: Tick) -> Packet<SimulationPacket> {
        Packet::new(
            tick,
            tick,
            Priority::Normal,
            SimulationPacket::Economy(EconomyPacket::PayRentDue { lease: self.id }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::population::HouseholdId;

    #[test]
    fn lease_builds_rent_due_message() {
        let lease = Lease {
            id: LeaseId(4),
            unit: BuildingUnitId(1),
            tenant: EconomicEntityId::Household(HouseholdId(0)),
            landlord: EconomicEntityId::Household(HouseholdId(1)),
            rent_per_period: Money(900),
        };

        let packet = lease.pay_rent_due(12);

        assert!(matches!(
            packet.payload,
            SimulationPacket::Economy(EconomyPacket::PayRentDue { lease: LeaseId(4) })
        ));
    }
}

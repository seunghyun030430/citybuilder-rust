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

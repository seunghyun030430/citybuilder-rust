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

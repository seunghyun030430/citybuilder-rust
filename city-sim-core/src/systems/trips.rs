use crate::world::{Location, PersonId, PersonIntent, PlaceId, World};
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct TripCompletion {
    pub person: PersonId,
    pub destination: PlaceId,
}

pub fn complete_due_trips(world: &mut World, tick: Tick) -> Vec<TripCompletion> {
    let mut completed = Vec::new();

    for person in &mut world.persons {
        let Location::OnTrip {
            to,
            started_at,
            eta_seconds,
            ..
        } = person.location
        else {
            continue;
        };

        if tick.saturating_sub(started_at) < Tick::from(eta_seconds) {
            continue;
        }

        person.location = Location::AtPlace(to);
        person.intent = PersonIntent::Idle;
        completed.push(TripCompletion {
            person: person.id,
            destination: to,
        });
    }

    completed
}

#[cfg(test)]
mod tests;

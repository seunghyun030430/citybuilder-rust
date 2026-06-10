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
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn completes_trips_after_their_eta() {
        let mut world = World::tiny_commute_city();
        let person_id = world.persons[0].id;
        let home = world.persons[0].home;
        let work = world.persons[0].work;
        world.persons[0].location = Location::OnTrip {
            from: home,
            to: work,
            started_at: 20,
            eta_seconds: 3,
        };
        world.persons[0].intent = PersonIntent::Commuting {
            destination: work,
            eta_seconds: 3,
        };

        assert!(complete_due_trips(&mut world, 22).is_empty());
        assert!(matches!(world.persons[0].location, Location::OnTrip { .. }));

        let completed = complete_due_trips(&mut world, 23);
        assert_eq!(
            completed,
            vec![TripCompletion {
                person: person_id,
                destination: work
            }]
        );
        assert_eq!(world.persons[0].location, Location::AtPlace(work));
        assert_eq!(world.persons[0].intent, PersonIntent::Idle);
    }
}

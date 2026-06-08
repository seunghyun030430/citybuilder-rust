use crate::world::{Location, PersonId, PersonIntent, PlaceId, PlaceKind, World};
use time::Tick;

#[derive(Debug, Clone)]
pub struct RenderSnapshot {
    pub tick: Tick,
    pub places: Vec<RenderPlace>,
    pub persons: Vec<RenderPerson>,
    pub queues: RenderQueues,
    pub last_event: Option<RenderEvent>,
}

impl RenderSnapshot {
    pub fn from_world(
        world: &World,
        tick: Tick,
        pending_queries: usize,
        pending_responses: usize,
    ) -> Self {
        Self {
            tick,
            places: world.places.iter().map(RenderPlace::from).collect(),
            persons: world.persons.iter().map(RenderPerson::from).collect(),
            queues: RenderQueues {
                pending_queries,
                pending_responses,
            },
            last_event: world.events.last().map(RenderEvent::from),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum RenderId {
    Person(PersonId),
    Place(PlaceId),
}

#[derive(Debug, Clone)]
pub struct RenderPlace {
    pub id: RenderId,
    pub place_id: PlaceId,
    pub name: String,
    pub kind: RenderPlaceKind,
    pub traffic_cell: u16,
}

impl From<&crate::world::Place> for RenderPlace {
    fn from(place: &crate::world::Place) -> Self {
        Self {
            id: RenderId::Place(place.id),
            place_id: place.id,
            name: place.name.clone(),
            kind: place.kind.into(),
            traffic_cell: place.traffic_cell,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RenderPlaceKind {
    Home,
    Work,
}

impl From<PlaceKind> for RenderPlaceKind {
    fn from(kind: PlaceKind) -> Self {
        match kind {
            PlaceKind::Home => Self::Home,
            PlaceKind::Work => Self::Work,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderPerson {
    pub id: RenderId,
    pub person_id: PersonId,
    pub name: String,
    pub home: PlaceId,
    pub work: PlaceId,
    pub location: RenderLocation,
    pub intent: RenderIntent,
}

impl From<&crate::world::Person> for RenderPerson {
    fn from(person: &crate::world::Person) -> Self {
        Self {
            id: RenderId::Person(person.id),
            person_id: person.id,
            name: person.name.clone(),
            home: person.home,
            work: person.work,
            location: person.location.into(),
            intent: (&person.intent).into(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RenderLocation {
    AtPlace(PlaceId),
    OnTrip { from: PlaceId, to: PlaceId },
}

impl From<Location> for RenderLocation {
    fn from(location: Location) -> Self {
        match location {
            Location::AtPlace(place) => Self::AtPlace(place),
            Location::OnTrip { from, to } => Self::OnTrip { from, to },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderIntent {
    Idle,
    WaitingForNavigation {
        destination: PlaceId,
    },
    Commuting {
        destination: PlaceId,
        eta_seconds: u32,
    },
}

impl From<&PersonIntent> for RenderIntent {
    fn from(intent: &PersonIntent) -> Self {
        match *intent {
            PersonIntent::Idle => Self::Idle,
            PersonIntent::WaitingForNavigation { destination } => {
                Self::WaitingForNavigation { destination }
            }
            PersonIntent::Commuting {
                destination,
                eta_seconds,
            } => Self::Commuting {
                destination,
                eta_seconds,
            },
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct RenderQueues {
    pub pending_queries: usize,
    pub pending_responses: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderEvent {
    pub tick: Tick,
    pub text: String,
}

impl From<&crate::world::Event> for RenderEvent {
    fn from(event: &crate::world::Event) -> Self {
        Self {
            tick: event.tick,
            text: event.text.clone(),
        }
    }
}

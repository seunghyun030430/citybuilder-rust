use crate::packets::NavigationPacket;

use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PersonId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PlaceId(pub usize);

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
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Location {
    AtPlace(PlaceId),
    OnTrip { from: PlaceId, to: PlaceId },
}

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

#[derive(Debug, Clone)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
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
            home,
            work,
            location: Location::AtPlace(home),
            intent: PersonIntent::Idle,
            applications: ApplicationMailbox::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub tick: Tick,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct World {
    pub persons: Vec<Person>,
    pub places: Vec<Place>,
    pub events: Vec<Event>,
}

impl World {
    pub fn tiny_commute_city() -> Self {
        let home = Place {
            id: PlaceId(0),
            name: "Home".to_owned(),
            kind: PlaceKind::Home,
            traffic_cell: 1,
        };
        let work = Place {
            id: PlaceId(1),
            name: "Office".to_owned(),
            kind: PlaceKind::Work,
            traffic_cell: 7,
        };
        Self {
            persons: vec![Person::new(PersonId(0), "Min", home.id, work.id)],
            places: vec![home, work],
            events: Vec::new(),
        }
    }

    pub fn place(&self, id: PlaceId) -> &Place {
        &self.places[id.0]
    }

    pub fn person_mut(&mut self, id: PersonId) -> &mut Person {
        &mut self.persons[id.0]
    }

    pub fn log(&mut self, tick: Tick, text: impl Into<String>) {
        self.events.push(Event {
            tick,
            text: text.into(),
        });
    }
}

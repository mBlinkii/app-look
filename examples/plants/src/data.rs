//! Plants and waterings. Days are counted from 1 January of year 1.

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Plant {
    pub id: u32,
    pub name: String,
    pub room: String,
    pub every: i32,
    pub last: Option<i32>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Watering {
    pub plant: u32,
    pub room: String,
    pub day: i32,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub plants: Vec<Plant>,
    pub waterings: Vec<Watering>,
    /// Rooms in the order they first appeared, so each keeps its color.
    pub rooms: Vec<String>,
    next_id: u32,
}

impl Plant {
    /// Days until water is needed; 0 = today, negative = overdue.
    pub fn due_in(&self, today: i32) -> i32 {
        self.last.map_or(0, |l| l + self.every - today)
    }
}

impl Data {
    /// Adds a plant (`id` = None) or changes an existing one.
    pub fn put(&mut self, id: Option<u32>, name: &str, room: &str, every: i32) {
        let room = match self.rooms.iter().find(|r| r.to_lowercase() == room.to_lowercase()) {
            Some(r) => r.clone(),
            None => {
                self.rooms.push(room.into());
                room.into()
            }
        };
        match self.plants.iter_mut().find(|p| Some(p.id) == id) {
            Some(p) => (p.name, p.room, p.every) = (name.into(), room, every),
            None => {
                self.next_id += 1;
                self.plants.push(Plant { id: self.next_id, name: name.into(), room, every, last: None });
            }
        }
    }

    /// Notes a watering, at most once per plant and day.
    pub fn water(&mut self, id: u32, day: i32) {
        let Some(p) = self.plants.iter_mut().find(|p| p.id == id) else { return };
        if p.last == Some(day) {
            return;
        }
        p.last = Some(day);
        self.waterings.push(Watering { plant: id, room: p.room.clone(), day });
    }

    pub fn delete(&mut self, id: u32) {
        self.plants.retain(|p| p.id != id);
    }

    pub fn room_index(&self, room: &str) -> usize {
        self.rooms.iter().position(|r| r == room).unwrap_or(0)
    }

    pub fn count(&self, from: i32, to: i32) -> usize {
        self.waterings.iter().filter(|w| (from..=to).contains(&w.day)).count()
    }

    /// Made-up sample data for `--demo`.
    pub fn demo(today: i32, german: bool) -> Self {
        let mut d = Data::default();
        let rooms = if german { ["Wohnzimmer", "Küche", "Balkon"] } else { ["Living room", "Kitchen", "Balcony"] };
        let list = if german {
            [("Monstera", 0, 7, 9), ("Basilikum", 1, 2, 2), ("Efeutute", 0, 6, 6), ("Lavendel", 2, 4, 1), ("Bogenhanf", 0, 14, 5), ("Minze", 1, 3, 1), ("Geranie", 2, 3, 0), ("Kaktus", 0, 21, 12)]
        } else {
            [("Monstera", 0, 7, 9), ("Basil", 1, 2, 2), ("Pothos", 0, 6, 6), ("Lavender", 2, 4, 1), ("Snake plant", 0, 14, 5), ("Mint", 1, 3, 1), ("Geranium", 2, 3, 0), ("Cactus", 0, 21, 12)]
        };
        for (name, room, every, ago) in list {
            d.put(None, name, rooms[room], every);
            let id = d.next_id;
            let mut days: Vec<i32> = (0..).map(|k| today - ago - k * every).take_while(|day| *day > today - 30).collect();
            days.reverse();
            days.into_iter().for_each(|day| d.water(id, day));
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_dates() {
        let mut d = Data::default();
        d.put(None, "A", "Hall", 5);
        let id = d.plants[0].id;
        assert_eq!(d.plants[0].due_in(100), 0, "never watered: today");
        d.water(id, 100);
        assert_eq!(d.plants[0].due_in(100), 5);
        assert_eq!(d.plants[0].due_in(107), -2);
        d.water(id, 100);
        assert_eq!(d.count(100, 100), 1, "only once a day");
    }

    #[test]
    fn rooms_keep_their_color() {
        let mut d = Data::default();
        d.put(None, "A", "Hall", 5);
        d.put(None, "B", "Attic", 5);
        d.put(None, "C", "hall", 5);
        assert_eq!(d.rooms, ["Hall", "Attic"]);
        d.delete(d.plants[0].id);
        assert_eq!(d.room_index("Attic"), 1);
    }
}

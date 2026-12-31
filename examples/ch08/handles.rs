// Records that refer to each other, by index instead of by reference.
#[derive(Debug, Clone, Copy, PartialEq)]
struct JobId { slot: usize, generation: u32 }

struct Table {
    slots: Vec<(u32, Option<&'static str>)>,
}

impl Table {
    fn insert(&mut self, name: &'static str) -> JobId {
        match self.slots.iter().position(|(_, v)| v.is_none()) {
            Some(slot) => {
                self.slots[slot].1 = Some(name);
                JobId { slot, generation: self.slots[slot].0 }
            }
            None => {
                self.slots.push((0, Some(name)));
                JobId { slot: self.slots.len() - 1, generation: 0 }
            }
        }
    }
    fn remove(&mut self, id: JobId) {
        if self.get(id).is_some() {
            self.slots[id.slot] = (id.generation + 1, None);
        }
    }
    fn get(&self, id: JobId) -> Option<&'static str> {
        let (generation, value) = *self.slots.get(id.slot)?;
        if generation == id.generation { value } else { None }
    }
}

fn main() {
    let mut t = Table { slots: Vec::new() };
    let old = t.insert("ada's report");
    t.remove(old);
    let new = t.insert("bo's poster");
    println!("same slot: {}", old.slot == new.slot);
    println!("old id: {:?}", t.get(old));
    println!("new id: {:?}", t.get(new));
}

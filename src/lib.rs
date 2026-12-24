use horizon_mod_sdk::{
    Mod, Registration, chat,
    input::{self, Event},
};
use std::collections::VecDeque;

/// Each key: its name, what the settings show, its default key and the command it sends.
const KEYS: [(&str, &str, &str, &str); 3] = [
    ("excavator", "Excavator on/off", "key.keyboard.g", "/sneakminer"),
    ("vein", "Vein miner on/off", "key.keyboard.h", "/sneakminer vein"),
    ("trees", "Tree felling on/off", "key.keyboard.j", "/sneakminer trees"),
];

struct Keys {
    /// Commands waiting to go out: the game takes one chat line a tick.
    queue: VecDeque<&'static str>,
}

impl Mod for Keys {
    fn init() -> Result<(Self, Registration), String> {
        for (name, label, key, _) in KEYS {
            input::register_key(name, label, key)?;
        }
        Ok((Keys { queue: VecDeque::new() }, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        for event in input::poll() {
            if let Event::KeyDown(k) = event {
                if let Some((_, _, _, command)) = KEYS.iter().find(|(name, ..)| *name == k) {
                    // A key held down by accident must not build up a long queue.
                    if self.queue.len() < 4 {
                        self.queue.push_back(command);
                    }
                }
            }
        }
        if let Some(command) = self.queue.pop_front() {
            chat::send(command);
        }
    }
}

horizon_mod_sdk::export_mod!(Keys);

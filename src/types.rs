use {
    std::{
        cell::RefCell,
        rc::Rc,
    },
    crate::constants,
};

pub struct KeyState {
    pub key: String,
    pub offset: usize,
}

impl KeyState {
    pub fn new(key: &String, offset: usize) -> Self {
        KeyState {
            key: key.to_string(),
            offset: offset,
        }
    }
}

pub struct AppState {
    pub working_key: String,
    pub cursor_offset: usize,
    pub playing_key: String,
    pub play_mode: u8,
}

impl AppState {
    pub fn new(working_key: String, cursor_offset: usize, playing_key: String, play_mode: u8) -> Self {
        AppState {
            working_key: working_key,
            cursor_offset: cursor_offset,
            playing_key: playing_key,
            play_mode: play_mode,
        }
    }

    #[allow(dead_code)]
    pub fn set_playing(&mut self) {
        self.play_mode = self.play_mode | constants::PLAY_BIT;
    }
    #[allow(dead_code)]
    pub fn reset_playing(&mut self) {
        self.play_mode = self.play_mode & !constants::PLAY_BIT;
    }
    #[allow(dead_code)]
    pub fn toggle_playing(&mut self) {
        self.play_mode = self.play_mode ^ constants::PLAY_BIT;
    }

    #[allow(dead_code)]
    pub fn set_shuffle(&mut self) {
        self.play_mode = self.play_mode | constants::SHUFFLE_BIT;
    }
    #[allow(dead_code)]
    pub fn reset_shuffle(&mut self) {
        self.play_mode = self.play_mode & !constants::SHUFFLE_BIT;
    }
    #[allow(dead_code)]
    pub fn toggle_shuffle(&mut self) {
        self.play_mode = self.play_mode ^ constants::SHUFFLE_BIT;
    }

    #[allow(dead_code)]
    pub fn reset_loop(&mut self) {
        self.play_mode = self.play_mode & !(constants::LOOP_BIT | constants::LOOP_MODE_BIT);
    }
    #[allow(dead_code)]
    pub fn set_loop_all(&mut self) {
        self.play_mode = self.play_mode | constants::LOOP_BIT | constants::LOOP_MODE_BIT;
    }
    #[allow(dead_code)]
    pub fn set_loop_one(&mut self) {
        self.play_mode = (self.play_mode | constants::LOOP_BIT) & !constants::LOOP_MODE_BIT;
    }
    #[allow(dead_code)]
    pub fn cycle_loop(&mut self) {
        match self.play_mode & (constants::LOOP_MODE_BIT | constants::LOOP_BIT) {
            constants::LOOP_BIT => self.reset_loop(),
            constants::LOOP_MODE_BIT | 0 => self.set_loop_all(),
            _ => self.set_loop_one(),
        };
    }
}

pub struct MusicTreeNode {
    pub name: String,
    pub children: Vec<usize>,
}

impl MusicTreeNode {
    pub fn new(name: String) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(MusicTreeNode {
            name,
            children: Vec::new(),
        }))
    }
}

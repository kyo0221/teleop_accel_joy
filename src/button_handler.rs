use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    A = 0,
    B = 1,
    X = 2,
    Y = 3,
    L1 = 4,
    R1 = 5,
    Back = 6,
    Start = 7,
    LPress = 9,
}

impl Button {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Button::A),
            1 => Some(Button::B),
            2 => Some(Button::X),
            3 => Some(Button::Y),
            4 => Some(Button::L1),
            5 => Some(Button::R1),
            6 => Some(Button::Back),
            7 => Some(Button::Start),
            9 => Some(Button::LPress),
            _ => None,
        }
    }
}

pub struct ButtonHandler {
    prev_buttons: Vec<i32>,
    last_pressed_time: HashMap<Button, Instant>,
    debounce_interval: Duration,
}

impl ButtonHandler {
    pub fn new(debounce_millis: u64) -> Self {
        Self {
            prev_buttons: vec![0; 13],
            last_pressed_time: HashMap::new(),
            debounce_interval: Duration::from_millis(debounce_millis),
        }
    }

    pub fn update(&mut self, buttons: &[i32]) {
        if buttons.len() > self.prev_buttons.len() {
            self.prev_buttons.resize(buttons.len(), 0);
        }
        let len = buttons.len().min(self.prev_buttons.len());
        self.prev_buttons[..len].copy_from_slice(&buttons[..len]);
    }

    pub fn is_pressed(&mut self, button: Button, buttons: &[i32]) -> bool {
        let button_index = button as usize;
        if button_index >= buttons.len() || button_index >= self.prev_buttons.len() {
            return false;
        }

        let now = Instant::now();
        let last_time = self.last_pressed_time.get(&button).copied().unwrap_or(Instant::now() - self.debounce_interval * 2);

        if buttons[button_index] == 1 &&
           self.prev_buttons[button_index] == 0 &&
           (now - last_time) > self.debounce_interval {
            self.last_pressed_time.insert(button, now);
            return true;
        }
        false
    }

    pub fn is_held(&self, button: Button, buttons: &[i32]) -> bool {
        let button_index = button as usize;
        if button_index >= buttons.len() {
            return false;
        }
        buttons[button_index] == 1
    }
}

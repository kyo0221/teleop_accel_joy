use std::time::Instant;

pub struct TrapezoidalPlanner {
    current_velocity: f64,
    target_velocity: f64,
    max_acceleration: f64,
    last_update: Instant,
}

impl TrapezoidalPlanner {
    pub fn new(max_acceleration: f64) -> Self {
        Self {
            current_velocity: 0.0,
            target_velocity: 0.0,
            max_acceleration,
            last_update: Instant::now(),
        }
    }

    pub fn set_target(&mut self, target: f64) {
        self.target_velocity = target;
    }

    pub fn update(&mut self) -> f64 {
        let now = Instant::now();
        let dt = (now - self.last_update).as_secs_f64();
        self.last_update = now;

        let error = self.target_velocity - self.current_velocity;
        let max_change = self.max_acceleration * dt;

        if error.abs() <= max_change {
            self.current_velocity = self.target_velocity;
        } else {
            self.current_velocity += error.signum() * max_change;
        }

        self.current_velocity
    }

    pub fn reset(&mut self) {
        self.current_velocity = 0.0;
        self.target_velocity = 0.0;
        self.last_update = Instant::now();
    }
}

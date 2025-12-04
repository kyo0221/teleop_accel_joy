use crate::button_handler::Button;
use std_msgs::msg::{String as RosString, Empty};
use std::sync::Arc;
use rclrs::Publisher;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteCommand {
    Straight,
    Stop,
    Left,
    Right,
    Roadside,
}

impl RouteCommand {
    pub fn as_str(&self) -> &str {
        match self {
            RouteCommand::Straight => "straight",
            RouteCommand::Stop => "stop",
            RouteCommand::Left => "left",
            RouteCommand::Right => "right",
            RouteCommand::Roadside => "roadside",
        }
    }

    pub fn from_buttons(buttons: &[i32]) -> Self {
        let y_pressed = buttons.get(Button::Y as usize).copied().unwrap_or(0) == 1;
        let a_pressed = buttons.get(Button::A as usize).copied().unwrap_or(0) == 1;
        let l1_pressed = buttons.get(Button::L1 as usize).copied().unwrap_or(0) == 1;
        let r1_pressed = buttons.get(Button::R1 as usize).copied().unwrap_or(0) == 1;

        if y_pressed {
            RouteCommand::Straight
        } else if a_pressed {
            RouteCommand::Stop
        } else if l1_pressed {
            RouteCommand::Left
        } else if r1_pressed {
            RouteCommand::Right
        } else {
            RouteCommand::Roadside
        }
    }
}

pub struct RoutePublisher {
    cmd_route_pub: Arc<Publisher<RosString>>,
    save_image_pub: Arc<Publisher<Empty>>,
    prev_command: RouteCommand,
}

impl RoutePublisher {
    pub fn new(
        cmd_route_pub: Arc<Publisher<RosString>>,
        save_image_pub: Arc<Publisher<Empty>>,
    ) -> Self {
        Self {
            cmd_route_pub,
            save_image_pub,
            prev_command: RouteCommand::Roadside,
        }
    }

    pub fn update(&mut self, buttons: &[i32]) {
        let current_command = RouteCommand::from_buttons(buttons);

        if current_command != self.prev_command {
            self.publish_route_command(&current_command);
            self.trigger_save_image();
            self.prev_command = current_command;
        }
    }

    fn publish_route_command(&self, command: &RouteCommand) {
        let mut msg = RosString::default();
        msg.data = command.as_str().to_string();
        let _ = self.cmd_route_pub.publish(msg);
    }

    fn trigger_save_image(&self) {
        let msg = Empty::default();
        let _ = self.save_image_pub.publish(msg);
    }
}

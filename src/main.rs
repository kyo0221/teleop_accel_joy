mod trapezoidal_planner;
mod button_handler;
mod route_publisher;

use anyhow::{Error, Result};
use rclrs::*;
use sensor_msgs::msg::Joy;
use geometry_msgs::msg::Twist;
use std_msgs::msg::{String as RosString, Empty};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use trapezoidal_planner::TrapezoidalPlanner;
use button_handler::ButtonHandler;
use route_publisher::RoutePublisher;

struct TeleopState {
    linear_planner: TrapezoidalPlanner,
    angular_planner: TrapezoidalPlanner,
    max_linear_velocity: f64,
    max_angular_velocity: f64,
    axis_linear: usize,
    axis_angular: usize,
    button_handler: ButtonHandler,
    route_publisher: RoutePublisher,
}

fn main() -> Result<(), Error> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let node = executor.create_node("teleop_accel_joy")?;

    let max_linear_velocity: f64 = node
        .declare_parameter("max_linear_velocity")
        .default(1.0)
        .mandatory()?
        .get();

    let max_angular_velocity: f64 = node
        .declare_parameter("max_angular_velocity")
        .default(1.0)
        .mandatory()?
        .get();

    let linear_acceleration: f64 = node
        .declare_parameter("linear_acceleration")
        .default(1.0)
        .mandatory()?
        .get();

    let angular_acceleration: f64 = node
        .declare_parameter("angular_acceleration")
        .default(1.0)
        .mandatory()?
        .get();

    let axis_linear: i64 = node
        .declare_parameter("axis_linear")
        .default(1)
        .mandatory()?
        .get();

    let axis_angular: i64 = node
        .declare_parameter("axis_angular")
        .default(0)
        .mandatory()?
        .get();

    let debounce_interval: i64 = node
        .declare_parameter("debounce_interval")
        .default(500)
        .mandatory()?
        .get();

    let cmd_vel_pub = node.create_publisher::<Twist>("cmd_vel")?;
    let cmd_vel_pub = Arc::new(cmd_vel_pub);

    let cmd_route_pub = node.create_publisher::<RosString>("cmd_route")?;
    let cmd_route_pub = Arc::new(cmd_route_pub);

    let save_image_pub = node.create_publisher::<Empty>("save_image")?;
    let save_image_pub = Arc::new(save_image_pub);

    let worker = node.create_worker(TeleopState {
        linear_planner: TrapezoidalPlanner::new(linear_acceleration),
        angular_planner: TrapezoidalPlanner::new(angular_acceleration),
        max_linear_velocity,
        max_angular_velocity,
        axis_linear: axis_linear as usize,
        axis_angular: axis_angular as usize,
        button_handler: ButtonHandler::new(debounce_interval as u64),
        route_publisher: RoutePublisher::new(Arc::clone(&cmd_route_pub), Arc::clone(&save_image_pub)),
    });

    let _subscription = worker.create_subscription::<Joy, _>(
        "joy",
        move |state: &mut TeleopState, msg: Joy| {
            let linear_target = if msg.axes.len() > state.axis_linear {
                msg.axes[state.axis_linear] as f64 * state.max_linear_velocity
            } else {
                0.0
            };

            let angular_target = if msg.axes.len() > state.axis_angular {
                msg.axes[state.axis_angular] as f64 * state.max_angular_velocity
            } else {
                0.0
            };

            state.linear_planner.set_target(linear_target);
            state.angular_planner.set_target(angular_target);

            state.route_publisher.update(&msg.buttons);
            state.button_handler.update(&msg.buttons);
        },
    )?;

    let cmd_vel_pub_clone = Arc::clone(&cmd_vel_pub);
    let worker_clone = Arc::clone(&worker);
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(10));

        let publisher = Arc::clone(&cmd_vel_pub_clone);
        let _ = worker_clone.run(move |state: &mut TeleopState| {
            let linear_vel = state.linear_planner.update();
            let angular_vel = state.angular_planner.update();

            let mut twist = Twist::default();
            twist.linear.x = linear_vel;
            twist.angular.z = angular_vel;

            let _ = publisher.publish(twist);
        });
    });

    println!("teleop_accel_joy node started");
    executor.spin(SpinOptions::default()).first_error()?;
    Ok(())
}

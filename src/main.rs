mod trapezoidal_planner;

use anyhow::{Error, Result};
use rclrs::*;
use sensor_msgs::msg::Joy;
use geometry_msgs::msg::Twist;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use trapezoidal_planner::TrapezoidalPlanner;

struct TeleopState {
    linear_planner: TrapezoidalPlanner,
    angular_planner: TrapezoidalPlanner,
    max_linear_velocity: f64,
    max_angular_velocity: f64,
    axis_linear: usize,
    axis_angular: usize,
}

fn main() -> Result<(), Error> {
    let mut executor = Context::default_from_env()?.create_basic_executor();
    let node = executor.create_node("teleop_accel_joy")?;

    // Declare parameters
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

    // Create publisher for cmd_vel
    let cmd_vel_pub = node.create_publisher::<Twist>("cmd_vel")?;
    let cmd_vel_pub = Arc::new(cmd_vel_pub);

    // Create worker with state
    let worker = node.create_worker(TeleopState {
        linear_planner: TrapezoidalPlanner::new(linear_acceleration),
        angular_planner: TrapezoidalPlanner::new(angular_acceleration),
        max_linear_velocity,
        max_angular_velocity,
        axis_linear: axis_linear as usize,
        axis_angular: axis_angular as usize,
    });

    // Create subscription for joy messages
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
        },
    )?;

    // Spawn a thread to publish cmd_vel at 100Hz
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

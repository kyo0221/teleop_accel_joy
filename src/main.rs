mod trapezoidal_planner;

use anyhow::Result;
use rclrs::{create_node, Context, Node, Publisher, QoSProfile, Subscription};
use sensor_msgs::msg::Joy;
use geometry_msgs::msg::Twist;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use trapezoidal_planner::TrapezoidalPlanner;

struct TeleopParams {
    max_linear_velocity: f64,
    max_angular_velocity: f64,
    linear_acceleration: f64,
    angular_acceleration: f64,
    axis_linear: usize,
    axis_angular: usize,
}

struct TeleopNode {
    node: Arc<Node>,
    cmd_vel_pub: Arc<Publisher<Twist>>,
    _joy_sub: Arc<Subscription<Joy>>,
    linear_planner: Arc<Mutex<TrapezoidalPlanner>>,
    angular_planner: Arc<Mutex<TrapezoidalPlanner>>,
    params: Arc<TeleopParams>,
}

impl TeleopNode {
    fn new(context: &Context) -> Result<Self> {
        let node = create_node(context, "teleop_accel_joy").unwrap();

        let max_linear_velocity = node
            .declare_parameter("max_linear_velocity")?
            .get::<f64>()?
            .unwrap_or(1.0);
        let max_angular_velocity = node
            .declare_parameter("max_angular_velocity")?
            .get::<f64>()?
            .unwrap_or(1.0);
        let linear_acceleration = node
            .declare_parameter("linear_acceleration")?
            .get::<f64>()?
            .unwrap_or(1.0);
        let angular_acceleration = node
            .declare_parameter("angular_acceleration")?
            .get::<f64>()?
            .unwrap_or(1.0);
        let axis_linear = node
            .declare_parameter("axis_linear")?
            .get::<i64>()?
            .unwrap_or(1) as usize;
        let axis_angular = node
            .declare_parameter("axis_angular")?
            .get::<i64>()?
            .unwrap_or(0) as usize;

        let params = Arc::new(TeleopParams {
            max_linear_velocity,
            max_angular_velocity,
            linear_acceleration,
            angular_acceleration,
            axis_linear,
            axis_angular,
        });

        let cmd_vel_pub = node
            .create_publisher::<Twist>("cmd_vel", QoSProfile::default())?;
        let cmd_vel_pub = Arc::new(cmd_vel_pub);

        let linear_planner = Arc::new(Mutex::new(TrapezoidalPlanner::new(linear_acceleration)));
        let angular_planner = Arc::new(Mutex::new(TrapezoidalPlanner::new(angular_acceleration)));

        let linear_planner_cb = linear_planner.clone();
        let angular_planner_cb = angular_planner.clone();
        let params_cb = params.clone();

        let joy_sub = node.create_subscription::<Joy, _>(
            "joy",
            QoSProfile::default(),
            move |msg: Joy| {
                let linear_target = if msg.axes.len() > params_cb.axis_linear {
                    msg.axes[params_cb.axis_linear] as f64 * params_cb.max_linear_velocity
                } else {
                    0.0
                };

                let angular_target = if msg.axes.len() > params_cb.axis_angular {
                    msg.axes[params_cb.axis_angular] as f64 * params_cb.max_angular_velocity
                } else {
                    0.0
                };

                linear_planner_cb.lock().unwrap().set_target(linear_target);
                angular_planner_cb.lock().unwrap().set_target(angular_target);
            },
        )?;

        Ok(Self {
            node,
            cmd_vel_pub,
            _joy_sub: Arc::new(joy_sub),
            linear_planner,
            angular_planner,
            params,
        })
    }

    fn spin(&self) {
        let cmd_vel_pub = self.cmd_vel_pub.clone();
        let linear_planner = self.linear_planner.clone();
        let angular_planner = self.angular_planner.clone();

        thread::spawn(move || {
            loop {
                let linear_vel = linear_planner.lock().unwrap().update();
                let angular_vel = angular_planner.lock().unwrap().update();

                let mut twist = Twist::default();
                twist.linear.x = linear_vel;
                twist.angular.z = angular_vel;

                let _ = cmd_vel_pub.publish(twist);

                thread::sleep(Duration::from_millis(10));
            }
        });
    }
}

fn main() -> Result<()> {
    let context = Context::new(std::env::args())?;
    let teleop_node = TeleopNode::new(&context)?;

    teleop_node.spin();

    rclrs::spin(teleop_node.node.clone()).map_err(|e| anyhow::anyhow!(e))
}

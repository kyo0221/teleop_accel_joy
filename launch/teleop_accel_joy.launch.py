import os
from launch import LaunchDescription
from launch_ros.actions import Node
from ament_index_python.packages import get_package_share_directory

def generate_launch_description():
    pkg_share = get_package_share_directory('teleop_accel_joy')
    params_file = os.path.join(pkg_share, 'config', 'teleop_params.yaml')

    teleop_node = Node(
        package='teleop_accel_joy',
        executable='teleop_accel_joy',
        name='teleop_accel_joy',
        parameters=[params_file],
        output='screen'
    )

    return LaunchDescription([
        teleop_node
    ])

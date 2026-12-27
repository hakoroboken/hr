pub const HELP: &str = "\
Generate a ROS 2 (ament_cmake) package.

Usage:
  hr pkg <PACKAGE_NAME> [Options]

Options:
  -n, --node <NAME>...    Nodes to create (src/<NAME>.cpp and its CMake block)
  -d, --dep <PACKAGE>...  Extra dependencies. Always added without this option:
                          rclcpp geometry_msgs std_msgs sensor_msgs nav_msgs
                          tf2_ros calamaro_msgs
  -l, --license <NAME>    License written to package.xml (default: Apache-2.0)
      --modern            Use target_link_libraries() instead of
                          ament_target_dependencies(). Selected automatically
                          when ROS_DISTRO is lyrical or rolling
  -h, --help              Show this help message
  -V, --version           Show the version

Example:
  hr pkg my_odometry -n icp_only_odometry
";

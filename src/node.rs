/// Minimal node source, so that the generated package builds as it is.
pub fn render(node: &str) -> String {
    let class = class_name(node);
    format!(
        r#"#include <memory>

#include <rclcpp/rclcpp.hpp>

class {class} : public rclcpp::Node
{{
public:
  {class}()
  : rclcpp::Node("{node}")
  {{
    RCLCPP_INFO(this->get_logger(), "{node} started");
  }}
}};

int main(int argc, char ** argv)
{{
  rclcpp::init(argc, argv);
  rclcpp::spin(std::make_shared<{class}>());
  rclcpp::shutdown();
  return 0;
}}
"#
    )
}

/// icp_only_odometry -> IcpOnlyOdometry
fn class_name(node: &str) -> String {
    node.split('_')
        .map(|word| word[..1].to_ascii_uppercase() + &word[1..])
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn class_name_is_pascal_case() {
        assert_eq!(super::class_name("icp_only_odometry"), "IcpOnlyOdometry");
        assert_eq!(super::class_name("lidar_2d"), "Lidar2d");
    }
}

use crate::args::PkgConfig;

/// Non-ROS libraries whose rosdep key or link name differs from the CMake name.
struct External {
    cmake: &'static str,
    rosdep: &'static str,
    link: &'static str,
    include: Option<&'static str>,
}

const EXTERNALS: [External; 3] = [
    External {
        cmake: "Eigen3",
        rosdep: "eigen",
        link: "Eigen3::Eigen",
        include: None,
    },
    External {
        cmake: "OpenCV",
        rosdep: "libopencv-dev",
        link: "${OpenCV_LIBS}",
        include: Some("${OpenCV_INCLUDE_DIRS}"),
    },
    External {
        cmake: "PCL",
        rosdep: "libpcl-all-dev",
        link: "${PCL_LIBRARIES}",
        include: Some("${PCL_INCLUDE_DIRS}"),
    },
];

fn external(dep: &str) -> Option<&'static External> {
    EXTERNALS.iter().find(|e| e.cmake == dep)
}

/// Name to write in package.xml for a dependency given by its CMake name.
pub fn rosdep_key(dep: &str) -> &str {
    external(dep).map_or(dep, |e| e.rosdep)
}

pub fn render(config: &PkgConfig) -> String {
    let mut out = format!(
        "\
cmake_minimum_required(VERSION 3.8)
project({})

if(CMAKE_COMPILER_IS_GNUCXX OR CMAKE_CXX_COMPILER_ID MATCHES \"Clang\")
  add_compile_options(-Wall -Wextra -Wpedantic)
endif()

find_package(ament_cmake REQUIRED)
",
        config.name
    );
    for dep in &config.deps {
        out += &format!("find_package({dep} REQUIRED)\n");
    }
    out.push('\n');

    if config.nodes.is_empty() {
        out += "# Node template: uncomment and replace \"my_node\" with your node name\n";
        let template = node_block("my_node", config) + "\n" + &install_block(&["my_node".into()]);
        for line in template.lines() {
            out += format!("# {line}").trim_end();
            out.push('\n');
        }
    } else {
        for node in &config.nodes {
            out += &node_block(node, config);
            out.push('\n');
        }
        out += &install_block(&config.nodes);
    }

    out += "\nament_package()\n";
    out
}

fn node_block(node: &str, config: &PkgConfig) -> String {
    let (externals, ros): (Vec<&str>, Vec<&str>) = config
        .deps
        .iter()
        .map(String::as_str)
        .partition(|d| external(d).is_some());
    let externals: Vec<&External> = externals.iter().filter_map(|d| external(d)).collect();

    let mut out = format!(
        "\
add_executable({node} src/{node}.cpp)
target_include_directories({node}
  SYSTEM PUBLIC
  $<BUILD_INTERFACE:${{CMAKE_CURRENT_SOURCE_DIR}}/include>
"
    );
    for include in externals.iter().filter_map(|e| e.include) {
        out += &format!("  {include}\n");
    }
    out += ")\n";

    let links = externals.iter().map(|e| e.link.to_string());
    if config.modern {
        out += &format!("target_link_libraries({node} PUBLIC\n");
        for link in ros.iter().map(|d| format!("${{{d}_TARGETS}}")).chain(links) {
            out += &format!("  {link}\n");
        }
        out += ")\n";
    } else {
        out += &format!("ament_target_dependencies({node} {})\n", ros.join(" "));
        if !externals.is_empty() {
            // No PUBLIC here: ament_target_dependencies() uses the plain
            // signature, and CMake does not allow mixing the two.
            let links: Vec<String> = links.collect();
            out += &format!("target_link_libraries({node} {})\n", links.join(" "));
        }
    }
    out
}

fn install_block(nodes: &[String]) -> String {
    let mut out = String::from("install(TARGETS\n");
    for node in nodes {
        out += &format!("  {node}\n");
    }
    out + "  DESTINATION lib/${PROJECT_NAME}\n)\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(nodes: &[&str], deps: &[&str], modern: bool) -> PkgConfig {
        PkgConfig {
            name: "foo".into(),
            nodes: nodes.iter().map(|s| s.to_string()).collect(),
            deps: deps.iter().map(|s| s.to_string()).collect(),
            license: "Apache-2.0".into(),
            modern,
        }
    }

    #[test]
    fn node_block_matches_the_requested_template() {
        let deps = [
            "rclcpp",
            "sensor_msgs",
            "geometry_msgs",
            "nav_msgs",
            "tf2_ros",
        ];
        let text = render(&config(&["icp_only_odometry"], &deps, false));
        assert!(text.contains(
            "\
add_executable(icp_only_odometry src/icp_only_odometry.cpp)
target_include_directories(icp_only_odometry
  SYSTEM PUBLIC
  $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
)
ament_target_dependencies(icp_only_odometry rclcpp sensor_msgs geometry_msgs nav_msgs tf2_ros)
"
        ));
    }

    #[test]
    fn modern_style_never_calls_the_removed_function() {
        let text = render(&config(&["a"], &["rclcpp", "Eigen3"], true));
        assert!(!text.contains("ament_target_dependencies"));
        assert!(text.contains("  ${rclcpp_TARGETS}\n  Eigen3::Eigen\n"));
    }

    #[test]
    fn without_nodes_the_template_is_commented_out() {
        let text = render(&config(&[], &["rclcpp"], false));
        assert!(text.contains("# add_executable(my_node src/my_node.cpp)\n"));
        assert!(!text.contains("\nadd_executable"));
    }
}

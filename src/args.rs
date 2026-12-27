/// Distributions whose ament_cmake no longer has ament_target_dependencies().
const MODERN_ONLY_DISTROS: [&str; 2] = ["lyrical", "rolling"];

/// Dependencies added to every package.
const DEFAULT_DEPS: [&str; 7] = [
    "rclcpp",
    "geometry_msgs",
    "std_msgs",
    "sensor_msgs",
    "nav_msgs",
    "tf2_ros",
    "calamaro_msgs",
];

/// Names CMake (or colcon) already uses for its own targets.
const RESERVED_TARGETS: [&str; 6] = ["all", "clean", "help", "install", "test", "uninstall"];

#[derive(Debug, Clone, PartialEq)]
pub struct PkgConfig {
    pub name: String,
    pub nodes: Vec<String>,
    pub deps: Vec<String>,
    pub license: String,
    /// true: target_link_libraries(), false: ament_target_dependencies()
    pub modern: bool,
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    Pkg(PkgConfig),
}

pub fn parse(args: &[String], ros_distro: &str) -> Result<Command, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(Command::Help);
    }
    match args.first().map(String::as_str) {
        None => Err("Missing command. Use '--help' to see the usage.".into()),
        Some("-V" | "--version") => Ok(Command::Version),
        Some("pkg") => parse_pkg(&args[1..], ros_distro).map(Command::Pkg),
        Some(other) => Err(format!(
            "Unknown command '{other}'. Use '--help' to see the usage."
        )),
    }
}

fn parse_pkg(args: &[String], ros_distro: &str) -> Result<PkgConfig, String> {
    let name = match args.first() {
        Some(name) if !name.starts_with('-') => name.clone(),
        _ => return Err("Missing package name: hr pkg <PACKAGE_NAME>".into()),
    };
    check_snake_case("package", &name)?;

    // Skip the package itself, so that calamaro_msgs can also be created.
    let deps = DEFAULT_DEPS
        .iter()
        .filter(|dep| **dep != name)
        .map(|dep| dep.to_string())
        .collect();

    let mut config = PkgConfig {
        name,
        nodes: Vec::new(),
        deps,
        license: "Apache-2.0".into(),
        modern: MODERN_ONLY_DISTROS.contains(&ros_distro),
    };

    let mut rest = &args[1..];
    while let Some((flag, tail)) = rest.split_first() {
        let count = tail.iter().take_while(|a| !a.starts_with('-')).count();
        let (values, next) = tail.split_at(count);
        rest = next;

        match flag.as_str() {
            "-n" | "--node" => {
                require_values(flag, values)?;
                for node in values {
                    check_snake_case("node", node)?;
                    if RESERVED_TARGETS.contains(&node.as_str()) {
                        return Err(format!("'{node}' is reserved by CMake as a target name."));
                    }
                    push_unique(&mut config.nodes, node);
                }
            }
            "-d" | "--dep" => {
                require_values(flag, values)?;
                for dep in values {
                    check_dependency(dep)?;
                    if *dep == config.name {
                        return Err(format!("Package '{dep}' cannot depend on itself."));
                    }
                    push_unique(&mut config.deps, dep);
                }
            }
            "-l" | "--license" => match values {
                [license] => config.license = license.clone(),
                _ => return Err(format!("'{flag}' takes exactly one value.")),
            },
            "--modern" if values.is_empty() => config.modern = true,
            _ => {
                let unexpected = if flag == "--modern" { &values[0] } else { flag };
                return Err(format!(
                    "Unexpected argument '{unexpected}'. Use '--help' to see the usage."
                ));
            }
        }
    }
    Ok(config)
}

fn require_values(flag: &str, values: &[String]) -> Result<(), String> {
    if values.is_empty() {
        return Err(format!("'{flag}' needs at least one value."));
    }
    Ok(())
}

fn push_unique(list: &mut Vec<String>, value: &str) {
    if !list.iter().any(|v| v == value) {
        list.push(value.to_string());
    }
}

/// ROS package/node naming: lowercase, digits and single underscores.
fn check_snake_case(kind: &str, name: &str) -> Result<(), String> {
    let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.contains("__")
        && !name.ends_with('_');
    if valid {
        Ok(())
    } else {
        Err(format!(
            "Invalid {kind} name '{name}'. Use snake_case such as 'my_{kind}' (a-z, 0-9, _)."
        ))
    }
}

fn check_dependency(name: &str) -> Result<(), String> {
    let valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if valid {
        Ok(())
    } else {
        Err(format!("Invalid dependency name '{name}'."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(line: &str, distro: &str) -> Result<PkgConfig, String> {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        match parse(&args, distro)? {
            Command::Pkg(config) => Ok(config),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn collects_multiple_values_and_removes_duplicates() {
        let c = pkg("pkg foo -n a b -d PCL rclcpp PCL nav_msgs -n c", "jazzy").unwrap();
        assert_eq!(c.nodes, ["a", "b", "c"]);
        assert_eq!(c.deps[..7], DEFAULT_DEPS);
        assert_eq!(c.deps[7..], ["PCL"]);
        assert!(!c.modern);
    }

    #[test]
    fn default_deps_are_always_added_once() {
        assert_eq!(pkg("pkg foo", "").unwrap().deps, DEFAULT_DEPS);
        let c = pkg("pkg foo -d calamaro_msgs", "").unwrap();
        assert_eq!(c.deps, DEFAULT_DEPS);
        assert_eq!(
            pkg("pkg calamaro_msgs", "").unwrap().deps,
            DEFAULT_DEPS[..6]
        );
    }

    #[test]
    fn selects_link_style_from_distro() {
        assert!(!pkg("pkg foo", "").unwrap().modern);
        assert!(!pkg("pkg foo", "humble").unwrap().modern);
        assert!(pkg("pkg foo", "lyrical").unwrap().modern);
        assert!(pkg("pkg foo --modern", "humble").unwrap().modern);
    }

    #[test]
    fn rejects_bad_input() {
        for line in [
            "pkg",
            "pkg -n a",
            "pkg Foo",
            "pkg ../foo",
            "pkg foo__bar",
            "pkg foo -n",
            "pkg foo -n test",
            "pkg foo -n a/b",
            "pkg foo -d a;b",
            "pkg foo -d foo",
            "pkg foo extra",
            "pkg foo --modern extra",
            "pkg foo --unknown",
        ] {
            assert!(pkg(line, "").is_err(), "should fail: {line}");
        }
    }
}

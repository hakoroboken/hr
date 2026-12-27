use crate::args::PkgConfig;
use crate::cmake::rosdep_key;

pub struct Maintainer {
    pub name: String,
    pub email: String,
}

pub fn render(config: &PkgConfig, maintainer: &Maintainer) -> String {
    let mut depends = String::new();
    for dep in &config.deps {
        depends += &format!("  <depend>{}</depend>\n", rosdep_key(dep));
    }
    format!(
        r#"<?xml version="1.0"?>
<?xml-model href="http://download.ros.org/schema/package_format3.xsd" schematypens="http://www.w3.org/2001/XMLSchema"?>
<package format="3">
  <name>{name}</name>
  <version>0.0.0</version>
  <description>TODO: Package description</description>
  <maintainer email="{email}">{user}</maintainer>
  <license>{license}</license>

  <buildtool_depend>ament_cmake</buildtool_depend>

{depends}
  <export>
    <build_type>ament_cmake</build_type>
  </export>
</package>
"#,
        name = config.name,
        email = escape(&maintainer.email),
        user = escape(&maintainer.name),
        license = escape(&config.license),
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_values_and_maps_rosdep_keys() {
        let config = PkgConfig {
            name: "foo".into(),
            nodes: vec![],
            deps: vec!["rclcpp".into(), "Eigen3".into()],
            license: "MIT".into(),
            modern: false,
        };
        let maintainer = Maintainer {
            name: "A & <B>".into(),
            email: "a@example.com".into(),
        };
        let xml = render(&config, &maintainer);
        assert!(
            xml.contains(r#"<maintainer email="a@example.com">A &amp; &lt;B&gt;</maintainer>"#)
        );
        assert!(xml.contains("<depend>eigen</depend>"));
    }
}

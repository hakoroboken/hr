# hr

ROS 2（ament_cmake）パッケージの `package.xml` と `CMakeLists.txt` を生成するCLIです。
ノード名を渡すと、ビルドに必要な記述と最小の `.cpp` まで生成します。

## インストール

```
cargo install --path .
```

`.deb` を作る場合は `cargo deb`（要 [cargo-deb](https://crates.io/crates/cargo-deb)）を使います。

## 使い方

ワークスペースのルート、または `src` の中で実行します。

```
hr pkg my_odometry -n icp_only_odometry
colcon build --packages-select my_odometry
```

| オプション | 内容 |
| --- | --- |
| `-n`, `--node <NAME>...` | 作成するノード（複数可） |
| `-d`, `--dep <PACKAGE>...` | 追加の依存パッケージ（複数可、通常は不要） |
| `-l`, `--license <NAME>` | ライセンス。既定値は `Apache-2.0` |
| `--modern` | `target_link_libraries()` 形式で出力 |

- `rclcpp`、`geometry_msgs`、`std_msgs`、`sensor_msgs`、`nav_msgs`、`tf2_ros`、`calamaro_msgs` は必ず依存に入ります。
- `-n` を省略すると、`CMakeLists.txt` にノードのテンプレートがコメントで入ります。
- maintainerには `git config` の `user.name` と `user.email` を使います。
- `Eigen3`、`OpenCV`、`PCL` は、`package.xml` に対応するrosdepキーを書きます。

## 生成されるファイル

```
my_odometry/
├── CMakeLists.txt
├── package.xml
├── include/my_odometry/
└── src/icp_only_odometry.cpp
```

## ROS 2のバージョンによる違い

`ament_target_dependencies()` はKiltedで非推奨になり、Lyrical以降では削除されています。
環境変数 `ROS_DISTRO` が `lyrical` か `rolling` のときは、自動で `target_link_libraries()` 形式になります。
それ以外でも `--modern` を付けると同じ形式で出力します。

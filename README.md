# ROS 2 Rust Development Environment (`lidar_visualizer`)

This project uses a Docker-based devcontainer to provide a fully configured ROS
2 and Rust development environment.

To ensure the ROS 2 message generators compile correctly without being
overwritten by Docker bind mounts, please follow the exact setup sequence below.

## Prerequisites

* [Docker](https://docs.docker.com/get-docker/) installed and running.
* [Visual Studio Code](https://code.visualstudio.com/) installed.
* The [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers) extension installed in VS Code.

## Environment Setup

### 1. Start the Devcontainer

1. Open this project folder in VS Code.
2. Press Ctrl+Shift+P (or Cmd+Shift+P on macOS) to open the Command Palette.
3. Select "Dev Containers: Reopen in Container".
4. Wait for the image to build and the container to start.

Alternatively, build the container from your terminal with

```bash
docker build -f .devcontainer/rust-dev/Dockerfile .devcontainer \
  --build-arg ROS_DISTRO=jazzy \
  --build-arg USER_UID=$(id -u) \
  --build-arg USER_GID=$(id -g) \
  -t lidar-visualizer-jazzy
```

And start it with

```bash
docker run -it --rm \
  --name lidar-visualizer-container \
  --user $(id -u):$(id -g) \
  -v $(pwd):/workspace/src/lidar_visualizer \
  -w /workspace \
  --network=host \
  lidar-visualizer-jazzy
```

### 2. Run instructions

#### Build

```bash
. /opt/ros/${ROS_DISTRO}/setup.bash
colcon build --packages-up-to lidar_visualizer
```

#### Run

On one terminal run:

```bash
. ./install/setup.bash
ros2 run lidar_visualizer lidar_visualizer
```

Alternatively, you can change the default ports for the web application and gRPC
server running:

```bash
ros2 run lidar_visualizer lidar_visualizer --ros-args \
    -p http_web_port:=<port_number> \
    -p grpc_port:=<port_number>
```

Open another terminal and reproduce the rosbag with the pre-recorded LiDAR information

```bash
. /opt/ros/${ROS_DISTRO}/setup.bash
ros2 bag play /workspace/src/lidar_visualizer/lidar_bag_recording_${ROS_DISTRO}
```

After opening
`http://localhost:<http_web_port>/?url=rerun+http://127.0.0.1:<grpc_port>/proxy`
in your browser, you should see something like this:

![alt text](assets/images/rerun.png)

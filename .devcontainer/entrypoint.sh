#!/bin/bash
set -e

ROS2_RUST_DIR="${WORKSPACE:-/workspace}/src/ros2_rust"
ROS_DISTRO=${ROS_DISTRO:-humble}

if [ ! -d "${ROS2_RUST_DIR}" ]; then
  git clone https://github.com/ros2-rust/ros2_rust.git "${ROS2_RUST_DIR}"
fi

source /opt/ros/${ROS_DISTRO}/setup.bash

exec "$@"

#!/bin/bash
set -e

ROS_DISTRO=${ROS_DISTRO:-humble}

source /opt/ros/${ROS_DISTRO}/setup.bash
source /usr/share/colcon_argcomplete/hook/colcon-argcomplete.bash

exec "$@"

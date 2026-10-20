ARG ROS_DISTRO=humble
ARG RUST_VERSION=1.95.0
ARG RERUN_VERSION=0.34.1

# Stage: rerun-cli, built in isolation so its cache survives unrelated edits
FROM ros:$ROS_DISTRO AS rerun-builder
ARG RUST_VERSION
ARG RERUN_VERSION
ENV RUSTUP_HOME=/opt/rustup
ENV CARGO_HOME=/opt/cargo
ENV PATH="${CARGO_HOME}/bin:${PATH}"

RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    ca-certificates \
    pkg-config \
    libssl-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain ${RUST_VERSION}

RUN --mount=type=cache,target=/opt/cargo/registry,sharing=locked \
    --mount=type=cache,target=/opt/cargo/git,sharing=locked \
    cargo install --locked --version ${RERUN_VERSION} rerun-cli \
    --no-default-features --features web_viewer,re_server

# Stage: devcontainer base image
FROM ros:$ROS_DISTRO AS base
ARG DEBIAN_FRONTEND=noninteractive

ARG USERNAME=dev
ARG USER_UID=1000
ARG USER_GID=1000

RUN groupadd -o --gid ${USER_GID} ${USERNAME} && \
    useradd -o --uid ${USER_UID} --gid ${USER_GID} -s "/bin/bash" -m ${USERNAME} && \
    apt-get install -y sudo && \
    echo "${USERNAME} ALL=NOPASSWD: ALL" > /etc/sudoers.d/${USERNAME} && \
    chmod 0440 /etc/sudoers.d/${USERNAME}

RUN usermod -a -G dialout $USERNAME

ARG RUST_VERSION=1.95.0

RUN mkdir -p /home/${USERNAME}/.local/share/bash-completion/completions/ && \
    chown -R ${USERNAME}:${USERNAME} /home/${USERNAME}/.local

USER ${USERNAME}

USER root

# Install dependencies
RUN sudo apt-get update && sudo apt-get install -y \
    curl \
    git \
    libclang-dev \
    libacl1-dev \
    libudev-dev \
    pkg-config \
    python3-vcstool \
    ssh \
    tmux \
    python3-pip \
    && sudo rm -rf /var/lib/apt/lists/*

# Install Rust
ENV RUSTUP_HOME="/opt/rustup"
ENV CARGO_HOME="/opt/cargo"
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y  --default-toolchain ${RUST_VERSION}
RUN . "${CARGO_HOME}/env" \
    && rustup component add clippy \
    && rustup component add rustfmt \
    && rustup target add x86_64-unknown-linux-gnu \
    && rustup completions bash cargo >> /home/${USERNAME}/.local/share/bash-completion/completions/cargo \
    && echo "export RUSTUP_HOME=${RUSTUP_HOME}" >> /etc/profile \
    && echo "export PATH=${CARGO_HOME}/bin:\${PATH}" >> /etc/profile
ENV PATH="$CARGO_HOME/bin/:$PATH"

# Install the colcon-cargo and colcon-ros-cargo plugins
RUN if [ "$ROS_DISTRO" = "humble" ] ;  \
    then pip install --upgrade pytest && pip install colcon-ros-cargo colcon-cargo ; \
    else pip install --break-system-packages pytest colcon-ros-cargo colcon-cargo ; fi

RUN chown -R ${USERNAME}:${USERNAME} "${CARGO_HOME}" && \
    chmod -R 775 "${CARGO_HOME}"
RUN chown -R ${USERNAME}:${USERNAME} "${RUSTUP_HOME}" && \
    chmod -R 775 "${RUSTUP_HOME}"

# Create the colcon workspace src directory
RUN mkdir -p /workspace/src && \
    chown -R ${USERNAME}:${USERNAME} /workspace

COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

WORKDIR /workspace

RUN git clone -b v0.7.0 https://github.com/ros2-rust/ros2_rust.git src/ros2_rust
RUN vcs import src < src/ros2_rust/ros2_rust_${ROS_DISTRO}.repos
RUN rosdep install --from-paths src --ignore-src -y

RUN chown -R ${USERNAME}:${USERNAME} /workspace && \
    chmod -R 755 /workspace

RUN echo "export PATH=${CARGO_HOME}/bin:\$PATH" >> /etc/profile

ENV TERM=xterm-256color
ENTRYPOINT ["/entrypoint.sh"]
CMD ["/bin/bash", "--login", "-i"]

FROM base AS full
ARG USERNAME=dev
COPY --from=rerun-builder --chown=${USERNAME}:${USERNAME} /opt/cargo/bin/rerun /opt/cargo/bin/rerun
FROM almalinux:9.9-minimal-20261116

RUN microdnf update -y && \
    microdnf install -y dnf && \
    dnf update -y && \
    dnf install -y \
        epel-release && \
    dnf update -y && \
    dnf config-manager --set-enabled crb && \
    dnf install -y \
        tar \
        xz \
        git \
        git-lfs \
        gcc \
        gcc-c++ \
        sudo && \
    dnf clean all && \
    rm -rf /var/cache/dnf

ARG HOST_UID=1000
ARG HOST_GID=1000

RUN groupadd -g ${HOST_GID} dev
RUN useradd -u ${HOST_UID} -g ${HOST_GID} dev
RUN usermod -aG wheel dev

USER dev

RUN curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh -s -- -y
    
WORKDIR /workspace
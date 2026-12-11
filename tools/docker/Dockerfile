# 多阶段构建：builder 编译 w3-relay，runtime 只承接二进制（ADR 0001 / ADR 0005）。
# 构建命令：docker build -f tools/docker/Dockerfile -t w3-relay .（上下文为仓库根）。

# 构建阶段：官方 Rust stable 工具链 + 固定 31.1 的 protoc。
FROM rust:slim-trixie AS builder

# rust-toolchain.toml 声明 stable，显式指定 RUSTUP_TOOLCHAIN=stable 与该通道保持一致；rustup 首次解析该通道会按需同步工具链，构建隐含 static.rust-lang.org 可达前提。
ENV RUSTUP_TOOLCHAIN=stable
# tools/scripts/setup_protoc.py 用 RUNNER_TEMP 建临时目录、用 GITHUB_PATH 记录解压出的 bin 目录。
ENV RUNNER_TEMP=/opt/protoc-tmp GITHUB_PATH=/opt/protoc-path

# python3 运行 tools/scripts/setup_protoc.py，ca-certificates 支撑 https 下载官方 release 资产。
RUN apt-get update && apt-get install -y --no-install-recommends python3 ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /build
COPY . .

# 复用 tools/setup_protoc.py 的 31.1 单一真值：显式锁 linux-x86_64 资产，
# 脚本内 libprotoc 31.1 校验通过后才写 GITHUB_PATH；版本不符英文报错非零退出、不回落系统 protoc。
RUN python3 tools/scripts/setup_protoc.py --platform linux-x86_64 \
    && ln -s "$(head -n 1 "$GITHUB_PATH")/protoc" /usr/local/bin/protoc \
    && protoc --version

RUN cargo build --release -p w3-relay

# 运行阶段：与 builder 同为 trixie 以匹配 glibc，带基本 shell 供列文件核验。
FROM debian:trixie-slim
COPY --from=builder /build/target/release/w3-relay /usr/local/bin/w3-relay

# relay 走 UDP，默认显式绑 0.0.0.0 以便端口映射后宿主机可达。
EXPOSE 9000/udp

# docker run <image> 的参数按 <bind-address> <player-count> [--melee] ... 原样透传。
ENTRYPOINT ["w3-relay"]
CMD ["0.0.0.0:9000", "2"]

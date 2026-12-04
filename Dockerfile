FROM ubuntu:24.04

RUN apt-get update && apt-get install --yes \
  build-essential \
  ca-certificates \
  curl \
  iproute2 \
  tmux

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
  | sh -s -- -y --profile minimal

ENV CARGO_TARGET_DIR=/target PATH=/root/.cargo/bin:$PATH

WORKDIR /src

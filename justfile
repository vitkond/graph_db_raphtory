#!/usr/bin/env just --justfile

build-docker:
  docker build --network host -t ai-store:0.0.1 .
push:
  npx jamsocket push ai-store ai-store:0.0.1
spawn:
  npx jamsocket spawn --grace=6000 ai-store
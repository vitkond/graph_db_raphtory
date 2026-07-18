################
##### Builder
FROM rust:alpine3.19 AS builder

ENV OPENSSL_STATIC=yes
ENV OPENSSL_LIB_DIR=/usr/lib/
ENV OPENSSL_INCLUDE_DIR=/usr/include/

WORKDIR /ai-store
RUN set -x && apk add --no-cache build-base pkgconfig musl-dev openssl-dev perl make curl git openssl-libs-static

COPY ./ ./
RUN set -x && \
        cargo build --release

RUN apk add upx

RUN upx --lzma --best ./target/release/ai-store -o ./app.upx

################
##### Runtime
FROM alpine:3.19 AS runtime

COPY --from=builder /ai-store/app.upx /usr/local/bin
COPY ./ci/.env /
COPY ./ci/providers-config.json /
EXPOSE 8080

CMD ["/usr/local/bin/app.upx"]
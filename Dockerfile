FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked

FROM debian:trixie-slim
COPY --from=build /src/target/release/conchiglia-cloud /usr/local/bin/
# A new volume takes over the owner of the folder.
RUN useradd --uid 10001 --user-group --no-create-home conchiglia \
    && install -d -o conchiglia -g conchiglia -m 700 /data
USER conchiglia
ENV CONCHIGLIA_CLOUD_DATA=/data
VOLUME /data
EXPOSE 8766
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s CMD ["conchiglia-cloud", "health"]
CMD ["conchiglia-cloud", "serve"]

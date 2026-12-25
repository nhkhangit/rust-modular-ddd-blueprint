FROM ubuntu:24.04
COPY --chmod=0555 target/release/app-server /usr/local/bin/app-server
USER 65532:65532
ENV APP_BIND=0.0.0.0:8890
EXPOSE 8890
ENTRYPOINT ["/usr/local/bin/app-server"]

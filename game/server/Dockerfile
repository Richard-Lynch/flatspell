FROM rust:1.100.1-slim@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS validator
WORKDIR /src
COPY Cargo.toml Cargo.lock releases.json opening.json dialogue.json visitors.json encounters.json stages.json build.rs ./
COPY src/ src/
COPY levels/ levels/
COPY assets/ assets/
COPY examples/validate_save.rs examples/
COPY tools/manifest.rs tools/
RUN --mount=type=cache,target=/usr/local/cargo/registry cargo build --release --locked --no-default-features --example validate_save

FROM python:3.14-slim@sha256:03d49e06b761277805c529646a538515c22d7b1e2240fc62b704b0e027a2ae2e
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 PYTHONPATH=/app/game/tools
WORKDIR /app/game/server
COPY server/requirements.txt .
RUN python -m pip install --no-cache-dir --only-binary=:all: --require-hashes -r requirements.txt
COPY tools/deploy.py tools/artbook.py ../tools/
COPY server/flatspell_site.py server/storage.py server/schema.sql server/starter.sqlite3 server/slots.py ./
COPY --from=validator /src/target/release/examples/validate_save /usr/local/bin/validate_save
ENV FLATSPELL_VALIDATOR=/usr/local/bin/validate_save
USER 10001:10001
EXPOSE 8040
HEALTHCHECK --interval=5s --timeout=3s --start-period=5s --retries=5 \
  CMD ["python","-c","import urllib.request; urllib.request.urlopen('http://127.0.0.1:8040/api/health',timeout=2).read()"]
CMD ["python","-m","uvicorn","flatspell_site:app","--host","0.0.0.0","--port","8040","--no-access-log","--no-server-header","--no-proxy-headers"]

FROM python:3.14-slim@sha256:03d49e06b761277805c529646a538515c22d7b1e2240fc62b704b0e027a2ae2e
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 PYTHONPATH=/app/game/tools
WORKDIR /app/game/server
COPY server/requirements.txt .
RUN python -m pip install --no-cache-dir --only-binary=:all: --require-hashes -r requirements.txt
COPY tools/deploy.py tools/artbook.py ../tools/
COPY server/flatspell_site.py .
USER 10001:10001
EXPOSE 8040
HEALTHCHECK --interval=5s --timeout=3s --start-period=5s --retries=5 \
  CMD ["python","-c","import urllib.request; urllib.request.urlopen('http://127.0.0.1:8040/api/health',timeout=2).read()"]
CMD ["python","-m","uvicorn","flatspell_site:app","--host","0.0.0.0","--port","8040","--no-access-log","--no-server-header","--no-proxy-headers"]

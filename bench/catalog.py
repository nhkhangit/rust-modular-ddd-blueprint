"""Start isolated Axum instances. Never accept a URL from the caller."""

import json
import os
import subprocess
from contextlib import contextmanager
from http.client import HTTPConnection
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/release/app-server"
ARTICLES = "/api/v1/catalog/articles"


def entry(index):
    return {
        "id": f"entry-{index}",
        "slug": f"case-{index}",
        "title": f"Architecture case {index}",
        "domain": "catalog",
    }


class Catalog:
    def __init__(self, process):
        self.process = process
        address = process.stdout.readline().strip()
        if not address.startswith("app-server listening on http://127.0.0.1:"):
            raise RuntimeError(f"Unexpected server startup: {address}")
        self.port = int(address.rsplit(":", 1)[1])
        self.http = HTTPConnection("127.0.0.1", self.port, timeout=2)
        assert self.get("/health")["enabled_modules"] == 1

    def get(self, path=ARTICLES):
        self.http.request("GET", path)
        response = self.http.getresponse()
        body = response.read()
        if response.status != 200:
            raise RuntimeError(f"HTTP {response.status} for {path}")
        return body.decode() if path == "/metrics" else json.loads(body)

    def publish(self, item):
        self.http.request(
            "POST", ARTICLES, json.dumps(item), {"Content-Type": "application/json"}
        )
        response = self.http.getresponse()
        body = json.loads(response.read())
        if response.status != 201 or body != item:
            raise RuntimeError(f"unexpected write {response.status}: {body}")


@contextmanager
def serve(binary=BINARY):
    env = dict(os.environ, APP_BIND="127.0.0.1:0", TOKIO_WORKER_THREADS="4")
    with subprocess.Popen(
        [binary], env=env, stdout=subprocess.PIPE, text=True
    ) as process:
        try:
            client = Catalog(process)
            try:
                yield client
            finally:
                client.http.close()
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=5)

from __future__ import annotations

import io
import json
import re
import selectors
import threading
import uuid
import weakref
from http.client import HTTPConnection, HTTPResponse, HTTPSConnection
from itertools import chain
from pathlib import Path
from typing import Any, Dict, Mapping
from urllib.parse import quote, urlencode, urlsplit

UNSET: Any = object()  # Not given. None is a value: it clears a setting.


class WavePostError(Exception):
    """The gateway refused or failed. `code` is a fixed word such as `DEVICE_NOT_FOUND`."""

    def __init__(self, status: int, code: str, message: str) -> None:
        super().__init__(f"{message} ({code})")
        self.status, self.code, self.message = status, code, message


class _KeepAlive:
    """Release this thread's connection when the thread or the client goes away."""

    def __init__(self, line: HTTPConnection) -> None:
        self.line = line
        weakref.finalize(self, line.close)


class Gateway:
    """The connection. Each thread keeps one open, because opening a new one for every request takes time."""

    def __init__(self, url: str, key: str, timeout: float) -> None:
        self._url, self._key, self._timeout = urlsplit(url.rstrip("/")), key, timeout
        self._mine = threading.local()

    def call(self, verb: str, path: str, given: Mapping[str, Any], file: bool = False, timeout: float | None = None) -> Any:
        fields = {name.rstrip("_"): v for name, v in given.items() if v is not UNSET and name != "self"}
        key = fields.pop("idempotency_key", None)
        if path == "/v1/media" and isinstance(fields["file"], (Path, bytes)):
            return self._upload(fields["file"])
        path = re.sub(r"\{(\w+)\}", lambda name: quote(str(fields.pop(name[1])), safe=""), path)
        headers = {"Idempotency-Key": key} if key else {}
        if verb in ("GET", "DELETE"):
            asked = {name: _query(v) for name, v in fields.items() if v is not None}
            return self._send(verb, f"{path}?{urlencode(asked)}" if asked else path, None, headers, file, timeout)
        headers["Content-Type"] = "application/json"
        return self._send(verb, path, json.dumps(self._stored(fields)).encode(), headers, file)

    def _stored(self, value: Any) -> Any:
        """Uploads every file in the input and puts its id in its place."""
        if isinstance(value, (Path, bytes)):
            stored = {"id": self._upload(value)["id"]}
            return {**stored, "name": value.name} if isinstance(value, Path) else stored
        if isinstance(value, dict):
            return {name: self._stored(v) for name, v in value.items()}
        return [self._stored(v) for v in value] if isinstance(value, (list, tuple)) else value

    def _upload(self, file: Path | bytes) -> Any:
        edge = uuid.uuid4().hex
        head = f'--{edge}\r\nContent-Disposition: form-data; name="file"; filename="file"\r\n\r\n'.encode()
        tail = f"\r\n--{edge}--\r\n".encode()
        with file.open("rb") if isinstance(file, Path) else io.BytesIO(file) as source:
            size = source.seek(0, 2)
            source.seek(0)
            headers = {
                "Content-Type": f"multipart/form-data; boundary={edge}",
                "Content-Length": str(len(head) + size + len(tail)),
            }
            body = chain([head], iter(lambda: source.read(1 << 18), b""), [tail])
            return self._send("POST", "/v1/media", body, headers)

    def _open(self, timeout: float | None = None) -> HTTPConnection:
        kind = HTTPSConnection if self._url.scheme == "https" else HTTPConnection
        return kind(self._url.hostname or "", self._url.port, timeout=timeout or self._timeout)

    def _send(
        self, verb: str, path: str, body: Any, headers: Dict[str, str], file: bool = False, timeout: float | None = None
    ) -> Any:
        headers["Authorization"] = f"Bearer {self._key}"
        if file:  # Its bytes are read later, so it gets a connection of its own.
            line = self._open(timeout)
            headers["Connection"] = "close"
        else:
            if not hasattr(self._mine, "connection"):
                self._mine.connection = _KeepAlive(self._open())
            line = self._mine.connection.line
            if line.sock and _ended(line.sock):
                line.close()
        try:
            line.request(verb, self._url.path + path, body, headers)
            answer: HTTPResponse = line.getresponse()
            if file and answer.status < 300:
                return answer
            content = answer.read()
        except BaseException:
            line.close()
            raise
        if answer.status < 300:
            return json.loads(content)
        try:
            error = json.loads(content)["error"]
            raise WavePostError(answer.status, error["code"], error["message"])
        except (ValueError, KeyError, TypeError):  # A proxy in front of the gateway answers with a page of its own.
            text = content[:200].decode(errors="replace") or answer.reason
            raise WavePostError(answer.status, f"HTTP_{answer.status}", text) from None


class Methods:
    def __init__(self, gateway: Gateway) -> None:
        self._gateway = gateway


def _query(value: Any) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    return ",".join(map(str, value)) if isinstance(value, (list, tuple)) else str(value)


def _ended(sock: Any) -> bool:
    """Something to read on a quiet connection means that the other side closed it."""
    with selectors.DefaultSelector() as look:
        look.register(sock, selectors.EVENT_READ)
        return bool(look.select(0))

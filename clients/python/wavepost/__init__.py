"""Client for WavePost, the self-hosted WhatsApp gateway."""
from __future__ import annotations

import hashlib
import hmac
import json
import time
from http.client import HTTPException
from typing import TYPE_CHECKING, Any, Iterable, Iterator, Mapping, cast

from ._api import Api
from ._gateway import Gateway, WavePostError

if TYPE_CHECKING:
    from .types import Event, WebhookEvent

__all__ = ["WavePost", "WavePostError", "read_webhook"]


class WavePost(Api):
    """Every operation of the gateway, in groups: `wavepost.messages.send_text(...)`. Threads may share one."""

    def __init__(self, url: str, key: str, *, timeout: float = 120) -> None:
        self._gateway = Gateway(url, key, timeout)
        super().__init__(self._gateway)

    def follow(
        self, *, events: Iterable[str] | None = None, device: str | None = None, after: int | None = None
    ) -> Iterator[Event]:
        """Every event as it happens. After a lost connection it goes on where it stopped.

        events: Names such as `message`, or `message.*` for all that begin with it. Everything when left out.
        device: One device. All that the key may use when left out.
        after: The `id` of the last event you have. What came after it is sent first.
        """
        names = None if events is None else list(events)
        is_open, wait = False, 1
        while True:
            try:
                # The gateway says something every 15 seconds. A minute of silence is a dead connection.
                fields = {"events": names, "device": device, "after": after}
                with self._gateway.call("GET", "/v1/events", fields, file=True, timeout=60) as answer:
                    is_open, wait = True, 1
                    for line in answer:
                        if not line.endswith(b"\n"):
                            break  # The connection ended mid-event. Resume at the last complete one.
                        if line.startswith(b"data:"):
                            event: Any = json.loads(line[5:])
                            after = after if event["id"] is None else event["id"]
                            yield event
            except WavePostError as error:
                if not is_open or error.status < 500:
                    raise
            except (OSError, HTTPException):
                if not is_open:
                    raise
            time.sleep(wait)
            wait = min(wait * 2, 30)


def read_webhook(body: bytes, headers: Mapping[str, str], secret: str) -> WebhookEvent | None:
    """The event in a request to your webhook, or None when the signature is wrong or older than five minutes.

    `body` has to be the body as it arrived, before anything parsed it.
    """
    given = {name.lower(): value for name, value in headers.items()}
    at = given.get("x-webhook-timestamp", "")
    right = "sha256=" + hmac.new(secret.encode(), at.encode() + b"." + body, hashlib.sha256).hexdigest()
    if not hmac.compare_digest(right.encode(), given.get("x-webhook-signature-256", "").encode()):
        return None
    return cast("WebhookEvent", json.loads(body)) if abs(time.time() - int(at)) <= 300 else None

"""Runs against a practice gateway: clients/try.sh starts one and sets WAVEPOST_URL and WAVEPOST_KEY."""
from __future__ import annotations

import os
import queue
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from typing import Any, Callable, Dict, List, Tuple

from wavepost import WavePost, WavePostError, read_webhook

URL, KEY = os.environ["WAVEPOST_URL"], os.environ["WAVEPOST_KEY"]
DEVICE, TO = "python", "447700900001"
wavepost = WavePost(URL, KEY)


def until(right: Callable[[], bool]) -> None:
    end = time.monotonic() + 20
    while not right():
        assert time.monotonic() < end, "waited 20 seconds"
        time.sleep(0.1)


class ClientTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        wavepost.devices.create(id=DEVICE)
        assert wavepost.devices.qr(device=DEVICE)["code"]
        until(lambda: wavepost.devices.get(device=DEVICE)["state"] == "logged_in")

    def listen(self, answer: Callable[[BaseHTTPRequestHandler], None]) -> str:
        class Hook(BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                answer(self)

            do_POST = do_GET

            def log_message(self, *_: Any) -> None:
                pass

        server = HTTPServer(("127.0.0.1", 0), Hook)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        return f"http://127.0.0.1:{server.server_port}"

    def test_a_text_is_sent_once_and_read(self) -> None:
        first = wavepost.messages.send_text(device=DEVICE, to=TO, text="Hello", idempotency_key="order-1")
        again = wavepost.messages.send_text(device=DEVICE, to=TO, text="Hello", idempotency_key="order-1")
        self.assertEqual(first["id"], again["id"])
        until(lambda: wavepost.messages.get(device=DEVICE, id=first["id"])["state"] in ("delivered", "read"))
        chats = wavepost.chats.list(device=DEVICE, limit=5)["chats"]
        self.assertIn(f"{TO}@s.whatsapp.net", [chat["id"] for chat in chats])

    def test_any_kind_of_message(self) -> None:
        self.assertEqual(wavepost.messages.send({"type": "text", "to": TO, "text": "Any"}, device=DEVICE)["kind"], "text")

    def test_a_file_arrives_as_it_was_sent(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            offer = Path(folder, "offer.txt")
            offer.write_text("The offer")
            sent = wavepost.messages.send_document(device=DEVICE, to=TO, file=offer, caption="For you")
            self.assertEqual(wavepost.media.upload(file=offer)["size"], 9)
        self.assertEqual(sent["kind"], "document")
        with wavepost.messages.file(device=DEVICE, id=sent["id"]) as file:
            self.assertEqual(file.read(), b"The offer")

    def test_an_error_has_its_status_and_code(self) -> None:
        with self.assertRaises(WavePostError) as caught:
            wavepost.chats.list(device="none")
        self.assertEqual((caught.exception.status, caught.exception.code), (404, "DEVICE_NOT_FOUND"))
        with self.assertRaises(WavePostError) as caught:
            next(WavePost(URL, "wrong").follow())
        self.assertEqual((caught.exception.status, caught.exception.code), (401, "UNKNOWN_KEY"))

    def test_live_events_arrive(self) -> None:
        send = lambda: wavepost.messages.send_text(device=DEVICE, to=TO, text="Live")  # noqa: E731
        threading.Timer(0.3, send).start()
        event = next(wavepost.follow(device=DEVICE, events=["message"]))
        assert event["event"] == "message"
        self.assertTrue(str(event["data"]["body"]).startswith("I read: "))

    def test_a_lost_stream_goes_on_after_the_last_event(self) -> None:
        asked: List[str] = []

        def answer(request: BaseHTTPRequestHandler) -> None:
            asked.append(request.path)
            request.send_response(200)
            request.end_headers()
            request.wfile.write(b': ready\n\ndata: {"id": %d, "event": "message", "data": {}}\n\n' % len(asked))
            request.wfile.write(b'data: {"id": ')

        live = WavePost(self.listen(answer), KEY).follow(events=["message", "call.*"])
        self.assertEqual([next(live)["id"], next(live)["id"]], [1, 2])
        self.assertEqual(asked, ["/v1/events?events=message%2Ccall.%2A", "/v1/events?events=message%2Ccall.%2A&after=1"])

    def test_a_webhook_is_believed_only_with_the_right_signature(self) -> None:
        came: queue.Queue[Tuple[bytes, Dict[str, str]]] = queue.Queue()

        def answer(request: BaseHTTPRequestHandler) -> None:
            came.put((request.rfile.read(int(request.headers["Content-Length"])), dict(request.headers)))
            request.send_response(200)
            request.end_headers()

        wavepost.webhooks.create(url=self.listen(answer), device=DEVICE, events=["message"], secret="a long secret")
        wavepost.messages.send_text(device=DEVICE, to=TO, text="Hook")
        body, headers = came.get(timeout=20)
        event = read_webhook(body, headers, "a long secret")
        assert event and event["event"] == "message"
        self.assertTrue(event["payload"]["from"])
        self.assertIsNone(read_webhook(body, headers, "another secret"))
        self.assertIsNone(read_webhook(body + b" ", headers, "a long secret"))
        self.assertIsNone(read_webhook(body, {**headers, "X-Webhook-Timestamp": "1700000000"}, "a long secret"))


if __name__ == "__main__":
    unittest.main()

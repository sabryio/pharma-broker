#!/usr/bin/env python3
"""A fake whatsclaw media route, for exercising the fetch without a live session.

Serves GET /api/messages/<id>/media for the session key it is given. A message id starting with
"big-" answers with more bytes than the cap, so the refusal path is exercised too.
"""
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

KEY = "dev-session-key"


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.headers.get("x-api-key") != KEY:
            self.send_response(401)
            self.end_headers()
            return

        payload = b"\xff\xd8\xff\xe0fake-jpeg-bytes" * 4 if "/big-" in self.path else b"\xff\xd8\xff\xe0fake-jpeg-bytes"

        self.send_response(200)
        self.send_header("content-type", "image/jpeg")
        self.send_header("content-length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", 8098), Handler).serve_forever()

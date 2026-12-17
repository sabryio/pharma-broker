#!/usr/bin/env python3
"""A fake OpenAI-compatible endpoint for exercising the model branch without a model.

It is a test double, not a model: it answers from the text it is given. A post containing BADJSON
gets a reply that is not JSON; one containing BADVALID gets JSON that fails validation; anything
else gets a valid reading.
"""
import json
from http.server import BaseHTTPRequestHandler, HTTPServer

VALID = {
    "kind": "offer",
    "medication_name": "اوجمنتين",
    "quantity": "20 علبه",
    "price": "95",
    "expiry": "4/27",
    "confidence": 92,
}


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))))
        text = body["messages"][-1]["content"]

        if "BADJSON" in text:
            content = "sorry, I cannot answer in JSON"
        elif "BADVALID" in text:
            content = json.dumps({**VALID, "kind": "maybe", "medication_name": " "})
        else:
            content = json.dumps(VALID)

        payload = json.dumps({"choices": [{"message": {"content": content}}]}).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", 8099), Handler).serve_forever()

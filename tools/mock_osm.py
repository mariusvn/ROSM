"""Fake OpenStreetMap server on 127.0.0.1 for testing rosm without touching the real database.

    python tools/mock_osm.py [port] [map.osm]

OAuth (authorize redirects straight back with a code, token returns "mock-token"), user details,
map download (serves the given .osm whatever the bbox), changeset create / upload / close with a real
diffResult, single-object reads. Every request is logged to stdout; the last osmChange is saved next to
this script as last_upload.osc. Set MOCK_CONFLICT=node:<id> to answer the next upload with a 409,
MOCK_FAIL=504 to answer it with that status.
"""
import json, os, sys, re, urllib.parse
import xml.etree.ElementTree as ET
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 9077
MAP = open(sys.argv[2], encoding="utf-8").read() if len(sys.argv) > 2 else "<osm version='0.6'/>"
HERE = os.path.dirname(os.path.abspath(__file__))
state = {"next_cs": 42, "next_id": 9_000_000_000, "conflict": os.environ.get("MOCK_CONFLICT"), "fail": os.environ.get("MOCK_FAIL")}


class H(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        print("MOCK", self.command, self.path, flush=True)

    def send(self, code, body, ctype="text/xml; charset=utf-8", headers=()):
        b = body.encode()
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(b)))
        for k, v in headers:
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(b)

    def body(self):
        n = int(self.headers.get("Content-Length", 0))
        return self.rfile.read(n).decode()

    def authed(self):
        if self.headers.get("Authorization") != "Bearer mock-token":
            self.send(401, "Couldn't authenticate you")
            return False
        return True

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        q = dict(urllib.parse.parse_qsl(u.query))
        if u.path == "/oauth2/authorize":
            assert q["code_challenge_method"] == "S256" and q["code_challenge"], q
            loc = q["redirect_uri"] + "?" + urllib.parse.urlencode({"code": "mock-code", "state": q["state"]})
            return self.send(302, "", headers=[("Location", loc)])
        if u.path == "/api/0.6/user/details.json":
            if self.authed():
                self.send(200, json.dumps({"user": {"display_name": "mock-user"}}), "application/json")
            return
        if u.path == "/api/0.6/map":
            return self.send(200, MAP)
        m = re.match(r"/api/0.6/(node|way|relation)/(\d+)(/full)?$", u.path)
        if m:
            kind, oid = m.group(1), m.group(2)
            return self.send(200, f"<osm version='0.6'><{kind} id='{oid}' version='99' lat='43.6' lon='3.9'><tag k='name' v='server'/></{kind}></osm>")
        self.send(404, "not found")

    def do_POST(self):
        u = urllib.parse.urlparse(self.path)
        if u.path == "/oauth2/token":
            f = dict(urllib.parse.parse_qsl(self.body()))
            ok = f.get("grant_type") == "authorization_code" and f.get("code") == "mock-code" and f.get("code_verifier")
            return self.send(200 if ok else 400, json.dumps({"access_token": "mock-token", "token_type": "Bearer"} if ok else {"error": "invalid_grant"}), "application/json")
        m = re.match(r"/api/0.6/changeset/(\d+)/upload$", u.path)
        if m and self.authed():
            osc = self.body()
            open(os.path.join(HERE, "last_upload.osc"), "w", encoding="utf-8").write(osc)
            if state["fail"]:
                code, state["fail"] = int(state["fail"]), None
                return self.send(code, "Gateway Timeout")
            if state["conflict"]:
                kind, oid = state["conflict"].split(":")
                state["conflict"] = None
                return self.send(409, f"Version mismatch: Provided 1, server had: 99 of {kind.capitalize()} {oid}")
            root = ET.fromstring(osc)
            out = ["<diffResult version='0.6'>"]
            for section in root:
                for el in section:
                    old = el.get("id")
                    if el.get("changeset") != m.group(1):
                        return self.send(409, f"Changeset mismatch on {el.tag} {old}")
                    if section.tag == "create":
                        state["next_id"] += 1
                        out.append(f"<{el.tag} old_id='{old}' new_id='{state['next_id']}' new_version='1'/>")
                    elif section.tag == "modify":
                        out.append(f"<{el.tag} old_id='{old}' new_id='{old}' new_version='{int(el.get('version')) + 1}'/>")
                    else:
                        out.append(f"<{el.tag} old_id='{old}'/>")
            out.append("</diffResult>")
            print("MOCK upload:", {s.tag: len(s) for s in root}, flush=True)
            return self.send(200, "".join(out))
        if not m:
            self.send(404, "not found")

    def do_PUT(self):
        u = urllib.parse.urlparse(self.path)
        if u.path == "/api/0.6/changeset/create" and self.authed():
            tags = re.findall(r"k='([^']*)' v='([^']*)'", self.body())
            print("MOCK changeset tags:", tags, flush=True)
            state["next_cs"] += 1
            return self.send(200, str(state["next_cs"]), "text/plain")
        if re.match(r"/api/0.6/changeset/\d+/close$", u.path) and self.authed():
            return self.send(200, "")


print(f"mock OSM on http://127.0.0.1:{PORT}", flush=True)
HTTPServer(("127.0.0.1", PORT), H).serve_forever()

"""Fake OpenStreetMap server on 127.0.0.1 for testing rosm without touching the real database.

    python tools/mock_osm.py [port] [map.osm]

OAuth (authorize redirects straight back with a code, token returns "mock-token"), user details,
map download (serves the given .osm whatever the bbox), changeset create / upload / close with a real
diffResult, single-object reads, and the reads of the pre-upload review (`nodes?nodes=`, `ways?ways=`,
`relations?relations=`, `way/<id>/full`), answered from the served map file. Every request is logged to stdout; the last osmChange is saved next to
this script as last_upload.osc. Set MOCK_CONFLICT=node:<id> to answer the next upload with a 409,
MOCK_FAIL=504 to answer it with that status.
"""
import json, os, sys, re, urllib.parse
import xml.etree.ElementTree as ET
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 9077
MAP_XML = open(sys.argv[2], encoding="utf-8").read() if len(sys.argv) > 2 else "<osm version='0.6'/>"
SCRIPT_DIRECTORY = os.path.dirname(os.path.abspath(__file__))
MAP_ELEMENTS = {(element.tag, element.get("id")): element for element in ET.fromstring(MAP_XML) if element.get("id")}
state = {"next_changeset_id": 42, "next_id": 9_000_000_000, "conflict": os.environ.get("MOCK_CONFLICT"), "fail": os.environ.get("MOCK_FAIL")}


class MockOsmHandler(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        print("MOCK", self.command, self.path, flush=True)

    def send(self, status, body, content_type="text/xml; charset=utf-8", headers=()):
        body_bytes = body.encode()
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body_bytes)))
        for name, value in headers:
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body_bytes)

    def read_body(self):
        length = int(self.headers.get("Content-Length", 0))
        return self.rfile.read(length).decode()

    def is_authorized(self):
        if self.headers.get("Authorization") != "Bearer mock-token":
            self.send(401, "Couldn't authenticate you")
            return False
        return True

    def do_GET(self):
        url = urllib.parse.urlparse(self.path)
        query = dict(urllib.parse.parse_qsl(url.query))
        if url.path == "/oauth2/authorize":
            assert query["code_challenge_method"] == "S256" and query["code_challenge"], query
            location = query["redirect_uri"] + "?" + urllib.parse.urlencode({"code": "mock-code", "state": query["state"]})
            return self.send(302, "", headers=[("Location", location)])
        if url.path == "/api/0.6/user/details.json":
            if self.is_authorized():
                self.send(200, json.dumps({"user": {"display_name": "mock-user"}}), "application/json")
            return
        if url.path == "/api/0.6/map":
            return self.send(200, MAP_XML)
        multi_match = re.match(r"/api/0.6/(nodes|ways|relations)$", url.path)
        if multi_match:
            kind = multi_match.group(1)[:-1]
            found = [MAP_ELEMENTS.get((kind, object_id)) for object_id in query.get(multi_match.group(1), "").split(",")]
            return self.send(200, "<osm version='0.6'>" + "".join(ET.tostring(element, encoding="unicode") for element in found if element is not None) + "</osm>")
        full_match = re.match(r"/api/0.6/way/(\d+)/full$", url.path)
        if full_match and ("way", full_match.group(1)) in MAP_ELEMENTS:
            way = MAP_ELEMENTS[("way", full_match.group(1))]
            nodes = [MAP_ELEMENTS[("node", nd.get("ref"))] for nd in way.findall("nd") if ("node", nd.get("ref")) in MAP_ELEMENTS]
            return self.send(200, "<osm version='0.6'>" + "".join(ET.tostring(element, encoding="unicode") for element in nodes + [way]) + "</osm>")
        match = re.match(r"/api/0.6/(node|way|relation)/(\d+)(/full)?$", url.path)
        if match:
            kind, object_id = match.group(1), match.group(2)
            return self.send(200, f"<osm version='0.6'><{kind} id='{object_id}' version='99' lat='43.6' lon='3.9'><tag k='name' v='server'/></{kind}></osm>")
        self.send(404, "not found")

    def do_POST(self):
        url = urllib.parse.urlparse(self.path)
        if url.path == "/oauth2/token":
            form = dict(urllib.parse.parse_qsl(self.read_body()))
            accepted = form.get("grant_type") == "authorization_code" and form.get("code") == "mock-code" and form.get("code_verifier")
            return self.send(200 if accepted else 400, json.dumps({"access_token": "mock-token", "token_type": "Bearer"} if accepted else {"error": "invalid_grant"}), "application/json")
        upload_match = re.match(r"/api/0.6/changeset/(\d+)/upload$", url.path)
        if upload_match and self.is_authorized():
            osm_change = self.read_body()
            open(os.path.join(SCRIPT_DIRECTORY, "last_upload.osc"), "w", encoding="utf-8").write(osm_change)
            if state["fail"]:
                status, state["fail"] = int(state["fail"]), None
                return self.send(status, "Gateway Timeout")
            if state["conflict"]:
                kind, object_id = state["conflict"].split(":")
                state["conflict"] = None
                return self.send(409, f"Version mismatch: Provided 1, server had: 99 of {kind.capitalize()} {object_id}")
            root = ET.fromstring(osm_change)
            diff_result = ["<diffResult version='0.6'>"]
            for section in root:
                for element in section:
                    old_id = element.get("id")
                    if element.get("changeset") != upload_match.group(1):
                        return self.send(409, f"Changeset mismatch on {element.tag} {old_id}")
                    if section.tag == "create":
                        state["next_id"] += 1
                        diff_result.append(f"<{element.tag} old_id='{old_id}' new_id='{state['next_id']}' new_version='1'/>")
                    elif section.tag == "modify":
                        diff_result.append(f"<{element.tag} old_id='{old_id}' new_id='{old_id}' new_version='{int(element.get('version')) + 1}'/>")
                    else:
                        diff_result.append(f"<{element.tag} old_id='{old_id}'/>")
            diff_result.append("</diffResult>")
            print("MOCK upload:", {section.tag: len(section) for section in root}, flush=True)
            return self.send(200, "".join(diff_result))
        if not upload_match:
            self.send(404, "not found")

    def do_PUT(self):
        url = urllib.parse.urlparse(self.path)
        if url.path == "/api/0.6/changeset/create" and self.is_authorized():
            tags = re.findall(r"k='([^']*)' v='([^']*)'", self.read_body())
            print("MOCK changeset tags:", tags, flush=True)
            state["next_changeset_id"] += 1
            return self.send(200, str(state["next_changeset_id"]), "text/plain")
        if re.match(r"/api/0.6/changeset/\d+/close$", url.path) and self.is_authorized():
            return self.send(200, "")


print(f"mock OSM on http://127.0.0.1:{PORT}", flush=True)
HTTPServer(("127.0.0.1", PORT), MockOsmHandler).serve_forever()

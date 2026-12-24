# Administration helper for the emulator tests: creates and deletes one bucket or container.
# It talks only to the three local emulators on 127.0.0.1 and holds only the published development key.
# It can also seed one object into the Google look-alike through its JSON upload interface, because that emulator does not accept the XML upload interface the adapter uses.
# For the storage-testbench look-alike (platform word testbench) it uses only the JSON interface: create, delete, put, get (bytes to standard output) and list (names to standard output), at the address in GOOGLE_TESTBENCH_HOST (default 127.0.0.1:9000).
# The command shim forwards every request unchanged to the testbench and only adds the response headers real Google always sends and the testbench omits on its XML-style interface (ETag, Last-Modified, and for uploads x-goog-generation), because the adapter's client refuses a reply without them. It prints its port on its first line and runs until killed.
# Usage: python3 -I emulator_admin.py create|delete s3|gs|azure NAME   or   put gs NAME OBJECT_PATH (bytes on standard input)
import base64, datetime, hashlib, hmac, json, os, re, sys, urllib.error, urllib.parse, urllib.request

AZURE_ACCOUNT = "devstoreaccount1"
AZURE_KEY = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw=="


def call(method, url, headers=None, body=None):
    request = urllib.request.Request(url, data=body, method=method, headers=headers or {})
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as problem:
        return problem.code, problem.read()


# Moto does not check signatures but treats a request with no credential as anonymous, which may not delete private objects.
S3_HEADERS = {"Authorization": "AWS4-HMAC-SHA256 Credential=testing/20260101/us-east-1/s3/aws4_request, SignedHeaders=host, Signature=00"}


def s3(action, name):
    base = "http://127.0.0.1:5001/" + name
    if action == "create":
        return call("PUT", base, S3_HEADERS)
    status, listing = call("GET", base, S3_HEADERS)
    for key in re.findall(rb"<Key>([^<]*)</Key>", listing):
        call("DELETE", base + "/" + urllib.parse.quote(key.decode()), S3_HEADERS)
    return call("DELETE", base, S3_HEADERS)


def gs(action, name):
    base = "http://127.0.0.1:4443/storage/v1/b"
    if action == "create":
        return call("POST", base + "?project=emulator", {"Content-Type": "application/json"}, json.dumps({"name": name}).encode())
    status, listing = call("GET", base + "/" + name + "/o")
    for item in json.loads(listing or b"{}").get("items", []):
        call("DELETE", base + "/" + name + "/o/" + urllib.parse.quote(item["name"], safe=""))
    return call("DELETE", base + "/" + name)


def testbench(action, name):
    base = "http://" + os.environ.get("GOOGLE_TESTBENCH_HOST", "127.0.0.1:9000") + "/storage/v1/b"
    if action == "create":
        return call("POST", base, {"Content-Type": "application/json"}, json.dumps({"name": name}).encode())
    status, listing = call("GET", base + "/" + name + "/o")
    for item in json.loads(listing or b"{}").get("items", []):
        call("DELETE", base + "/" + name + "/o/" + urllib.parse.quote(item["name"], safe=""))
    return call("DELETE", base + "/" + name)


def azure(action, name):
    method = "PUT" if action == "create" else "DELETE"
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%a, %d %b %Y %H:%M:%S GMT")
    version = "2021-08-06"
    canonical_headers = "x-ms-date:" + stamp + "\nx-ms-version:" + version + "\n"
    resource = "/" + AZURE_ACCOUNT + "/" + AZURE_ACCOUNT + "/" + name + "\nrestype:container"
    to_sign = method + "\n" * 12 + canonical_headers + resource
    signature = base64.b64encode(hmac.new(base64.b64decode(AZURE_KEY), to_sign.encode(), hashlib.sha256).digest()).decode()
    headers = {"x-ms-date": stamp, "x-ms-version": version, "Authorization": "SharedKey " + AZURE_ACCOUNT + ":" + signature}
    return call(method, "http://127.0.0.1:10000/" + AZURE_ACCOUNT + "/" + name + "?restype=container", headers)


if sys.argv[1] == "put":
    if sys.argv[2] == "testbench":
        sys.exit("put is for the Google look-alike fake-gcs-server only; the testbench is written through the adapter")
    status, body = call("POST", "http://127.0.0.1:4443/upload/storage/v1/b/" + sys.argv[3] + "/o?uploadType=media&name=" + urllib.parse.quote(sys.argv[4], safe=""), {"Content-Type": "application/octet-stream"}, sys.stdin.buffer.read())
    print(status)
    sys.exit(0 if status < 300 else 1)
def shim():
    import http.server, email.utils
    host = os.environ.get("GOOGLE_TESTBENCH_HOST", "127.0.0.1:9000")

    class Forward(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *arguments):
            pass

        def handle_any(self):
            body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
            headers = {key: value for key, value in self.headers.items() if key.lower() not in ("host", "connection")}
            request = urllib.request.Request("http://" + host + self.path, data=body if self.command in ("PUT", "POST") else None, method=self.command, headers=headers)
            try:
                with urllib.request.urlopen(request, timeout=30) as response:
                    status, data, reply = response.status, response.read(), response.headers
            except urllib.error.HTTPError as problem:
                status, data, reply = problem.code, problem.read(), problem.headers
            self.send_response(status)
            names = set()
            for key, value in reply.items():
                if key.lower() not in ("transfer-encoding", "connection", "content-length", "content-range", "server", "date"):
                    self.send_header(key, value)
                    names.add(key.lower())
            generation = reply.get("x-goog-generation") or str(len(data))
            if "etag" not in names:
                self.send_header("ETag", '"' + generation + '"')
            if "last-modified" not in names:
                self.send_header("Last-Modified", email.utils.formatdate(usegmt=True))
            if self.command == "PUT" and "x-goog-generation" not in names:
                self.send_header("x-goog-generation", generation)
            if self.command == "HEAD":
                self.send_header("Content-Length", reply.get("x-goog-stored-content-length") or reply.get("Content-Length") or "0")
            else:
                self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(data)

        do_GET = do_PUT = do_POST = do_HEAD = do_DELETE = handle_any

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Forward)
    print(server.server_address[1], flush=True)
    server.serve_forever()


if sys.argv[1] == "shim":
    shim()
if sys.argv[1] in ("get", "list"):
    base = "http://" + os.environ.get("GOOGLE_TESTBENCH_HOST", "127.0.0.1:9000") + "/storage/v1/b/" + sys.argv[3] + "/o"
    if sys.argv[1] == "get":
        status, body = call("GET", base + "/" + urllib.parse.quote(sys.argv[4], safe="") + "?alt=media")
        sys.stdout.buffer.write(body)
    else:
        status, body = call("GET", base + "?prefix=" + urllib.parse.quote(sys.argv[4], safe=""))
        sys.stdout.write("\n".join(sorted(item["name"] for item in json.loads(body or b"{}").get("items", []))))
    sys.exit(0 if status < 300 else 1)
action, platform, name = sys.argv[1:4]
status, body = {"s3": s3, "gs": gs, "testbench": testbench, "azure": azure}[platform](action, name)
print(status)
sys.exit(0 if status < 300 or action == "delete" else 1)

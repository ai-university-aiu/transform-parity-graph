# Administration helper for the emulator tests: creates and deletes one bucket or container.
# It talks only to the three local emulators on 127.0.0.1 and holds only the published development key.
# It can also seed one object into the Google look-alike through its JSON upload interface, because that emulator does not accept the XML upload interface the adapter uses.
# Usage: python3 -I emulator_admin.py create|delete s3|gs|azure NAME   or   put gs NAME OBJECT_PATH (bytes on standard input)
import base64, datetime, hashlib, hmac, json, re, sys, urllib.error, urllib.parse, urllib.request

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
    status, body = call("POST", "http://127.0.0.1:4443/upload/storage/v1/b/" + sys.argv[3] + "/o?uploadType=media&name=" + urllib.parse.quote(sys.argv[4], safe=""), {"Content-Type": "application/octet-stream"}, sys.stdin.buffer.read())
    print(status)
    sys.exit(0 if status < 300 else 1)
action, platform, name = sys.argv[1:4]
status, body = {"s3": s3, "gs": gs, "azure": azure}[platform](action, name)
print(status)
sys.exit(0 if status < 300 or action == "delete" else 1)

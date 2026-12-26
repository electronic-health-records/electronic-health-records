#!/usr/bin/env python3
"""Try what the example deployment claims: python3 check.py <state directory>, or `example.sh check`.

It connects from this machine as a browser would, signs in as a new person with a password and a second factor, and looks
from inside the containers for the ways round. Each line is one claim; the exit code is 1 when any failed. A claim that
something is refused is tried beside one that has to work, so that a stack that answers nothing does not pass.
It adds one person to the sign-in service and takes them out again, and it writes no patient data.
"""
import hashlib
import hmac
import html
import json
import os
import re
import shutil
import socket
import ssl
import struct
import subprocess
import sys
import tempfile
import time
import urllib.parse
from http.client import HTTPSConnection

STATE = os.path.abspath(sys.argv[1])
HERE = os.path.dirname(os.path.abspath(__file__))
SERVER = os.path.join(STATE, "server")
PROJECT = os.environ["EHR_EXAMPLE_NAME"]
PORT = int(os.environ["EHR_EXAMPLE_PORT"])
RECORD, SIGN_IN = os.environ["EHR_EXAMPLE_RECORD_HOST"], os.environ["EHR_EXAMPLE_SIGN_IN_HOST"]
API_IMAGE = os.environ.get("EHR_EXAMPLE_API_IMAGE") or "localhost/electronic-health-record-service:example"
failures = []


def claim(text, true, detail=""):
    print(("ok      " if true else "FAILED  ") + text + ("" if true or not detail else f"\n        {detail}"), flush=True)
    if not true:
        failures.append(text)


def secret(name):
    with open(os.path.join(SERVER, name), encoding="utf-8") as f:
        return f.read()


def run(*command, **kwargs):
    return subprocess.run(command, capture_output=True, text=True, timeout=180, check=False, **kwargs)


def inside(service, *command):
    """Run a command in a service's container."""
    return run("podman", "exec", f"{PROJECT}-{service}-1", *command)


def tls(version=None, authority=True):
    context = ssl.create_default_context(cafile=os.path.join(SERVER, "ca.crt") if authority else None)
    context.verify_flags |= ssl.VERIFY_X509_STRICT  # as Python 3.13 does by itself: an older one would let a poor certificate by
    if version:
        context.minimum_version = context.maximum_version = version
    return context


def handshake(host, context):
    """The version and cipher agreed with the edge, or the reason that there was none."""
    try:
        with socket.create_connection(("127.0.0.1", PORT), timeout=10) as raw:
            with context.wrap_socket(raw, server_hostname=host) as s:
                return s.version(), s.cipher()[0]
    except (ssl.SSLError, ConnectionError) as e:
        return None, str(e)


class Connection(HTTPSConnection):
    """The example's names are in no DNS: every one of them is this machine."""

    def connect(self):
        raw = socket.create_connection(("127.0.0.1", self.port), timeout=60)
        self.sock = self._context.wrap_socket(raw, server_hostname=self.host)


class Browser:
    def __init__(self):
        self.cookies = {}
        self.set = []

    def ask(self, url, form=None, method=None, follow=True):
        for _ in range(12):
            parts = urllib.parse.urlsplit(url)
            connection = Connection(parts.hostname, parts.port, context=tls(), timeout=60)
            jar = self.cookies.setdefault(parts.hostname, {})
            headers = {"cookie": "; ".join(f"{k}={v}" for k, v in jar.items())} if jar else {}
            body = None
            if form is not None:
                body = urllib.parse.urlencode(form)
                headers["content-type"] = "application/x-www-form-urlencoded"
            path = parts.path + ("?" + parts.query if parts.query else "")
            connection.request(method or ("POST" if form is not None else "GET"), path or "/", body, headers)
            answer = connection.getresponse()
            text = answer.read().decode("utf-8", "replace")
            for line in answer.headers.get_all("set-cookie") or []:
                self.set.append(line)
                name, _, value = line.split(";")[0].partition("=")
                if value:
                    jar[name] = value
                else:
                    jar.pop(name, None)
            connection.close()
            if answer.status not in (301, 302, 303, 307) or not follow:
                return url, answer, text
            url, form, method = urllib.parse.urljoin(url, answer.headers["location"]), None, None
        raise RuntimeError("too many redirects")


def form_of(text):
    """Where the page's form is sent."""
    found = re.search(r'<form[^>]*action="([^"]+)"', text)
    return html.unescape(found.group(1)) if found else None


def code(key, step):
    digest = hmac.new(key, struct.pack(">Q", step), hashlib.sha1).digest()
    at = digest[-1] & 15
    return f"{(struct.unpack('>I', digest[at:at + 4])[0] & 0x7FFFFFFF) % 1000000:06d}"


def page(text):
    title = re.search(r"<title>(.*?)</title>", text, re.S)
    heading = re.search(r'id="kc-page-title"[^>]*>(.*?)<', text, re.S)
    return " / ".join(" ".join(m.group(1).split()) for m in (title, heading) if m) or text[:200]


def transport():
    for host in (RECORD, SIGN_IN):
        version, cipher = handshake(host, tls())
        claim(f"{host} speaks TLS 1.3 ({cipher})", version == "TLSv1.3", cipher)
        version, why = handshake(host, tls(ssl.TLSVersion.TLSv1_2))
        claim(f"{host} refuses TLS 1.2", version is None, f"agreed {version}")
    version, why = handshake(RECORD, tls(authority=False))
    claim("a client that does not trust the example's authority is told so", version is None and "verify failed" in why, why)
    with socket.create_connection(("127.0.0.1", PORT), timeout=10) as plain:
        plain.sendall(f"GET / HTTP/1.1\r\nHost: {RECORD}\r\nConnection: close\r\n\r\n".encode())
        first = plain.recv(200).decode("latin-1").splitlines()[:1]
    claim("a request in the clear is not served", bool(first) and " 400 " in first[0], str(first))
    names = run("podman", "ps", "--filter", f"label=com.docker.compose.project={PROJECT}", "--format", "{{.Names}}").stdout.split()
    published = {}
    for name in names:
        ports = json.loads(run("podman", "inspect", name).stdout)[0]["HostConfig"]["PortBindings"] or {}
        published[name] = [f"{b['HostIp']}:{b['HostPort']}" for bound in ports.values() for b in bound or []]
    claim(
        "one port is open on this machine, the edge's, and only to this machine",
        len(names) >= 7 and {n: p for n, p in published.items() if p} == {f"{PROJECT}-edge-1": [f"127.0.0.1:{PORT}"]},
        str(published),
    )
    _, answer, _ = Browser().ask(f"https://{RECORD}:{PORT}/", follow=False)
    claim("browsers are told to use TLS from now on (HSTS)", "max-age=31536000" in (answer.headers["strict-transport-security"] or ""))


def sign_in():
    record, identity = f"https://{RECORD}:{PORT}", f"https://{SIGN_IN}:{PORT}"
    status = lambda url, **k: Browser().ask(url, follow=False, **k)[1].status
    claim("the sign-in service answers", status(identity + "/realms/ehr") == 200)
    shut = ["/admin/", "/admin/master/console/", "/realms/master", "/realms/ehr/account/", "/metrics", "/health"]
    open_ones = [p for p in shut if status(identity + p) != 404]
    claim("its administration, master realm and account pages are not reachable", not open_ones, str(open_ones))
    claim("the record asks who is calling", status(record + "/api/proxy/api/audit/verify") == 401)

    name = "check-" + os.urandom(4).hex()
    made = run("sh", os.path.join(HERE, "example.sh"), "add-user", name, "auditor", env={**os.environ, "EHR_EXAMPLE_STATE": STATE})
    first = made.stdout.strip().splitlines()[-1] if made.returncode == 0 and made.stdout.strip() else ""
    claim("a person can be added", bool(first), made.stderr[-300:])
    if not first:
        return
    try:
        person(record, identity, name, first)
    finally:
        inside("identity", "bash", "-c", f"""k=/opt/keycloak/bin/kcadm.sh; c="--config /tmp/check.config"
$k config credentials $c --server http://localhost:8080 --realm master --user admin --password "$(cat /run/secrets/admin_password)"
$k delete "users/$($k get users $c -r ehr -q username={name} -q exact=true --fields id --format csv --noquotes)" $c -r ehr
rm -f /tmp/check.config""")


def person(record, identity, name, first):
    grant = {"grant_type": "password", "client_id": "ehr-web", "username": name, "password": first, "scope": "openid"}
    _, answer, text = Browser().ask(identity + "/realms/ehr/protocol/openid-connect/token", form=grant)
    claim("a password cannot be exchanged for a token without a browser", answer.status in (400, 401) and "unauthorized_client" in text, text[:200])

    browser = Browser()
    _, _, text = browser.ask(record + "/auth/login")
    password = "Example-" + os.urandom(12).hex()
    key, asked = None, []
    # The pages come in the order that the sign-in service chooses: a password, a device, a new password.
    for _ in range(6):
        where = form_of(text)
        if not where:
            break
        if 'name="totpSecret"' in text:
            asked.append("device")
            key = html.unescape(re.search(r'name="totpSecret"[^>]*value="([^"]+)"', text).group(1)).encode()
            step = int(time.time()) // 30
            url, answer, text = browser.ask(where, {"totp": code(key, step), "totpSecret": key.decode(), "userLabel": "check"})
        elif 'name="password-new"' in text:
            asked.append("new password")
            url, answer, text = browser.ask(where, {"password-new": password, "password-confirm": password})
        elif 'name="username"' in text and "password" not in asked:
            asked.append("password")
            url, answer, text = browser.ask(where, {"username": name, "password": first})
        else:
            break
    claim("a new person has to set up a device and choose a password", {"device", "new password"} <= set(asked), f"{asked}; {page(text)}")
    session = [c for c in browser.set if c.startswith("__Host-") and "session" in c.split("=")[0]]
    claim(
        "and is then signed in, with a cookie that only TLS carries and no script reads",
        bool(session) and all("Secure" in c and "HttpOnly" in c for c in session),
        f"{url} {answer.status}; {page(text)}",
    )
    # They set up a device and were not asked for a code, so their token names a password only, as every token would if the
    # sign-in service were changed to stop asking.
    url, answer, text = browser.ask(record + "/api/proxy/api/audit/verify")
    claim("the record refuses a sign-in that used no code, and says what to do", answer.status == 403 and "sign in again with your code" in text, f"{answer.status} {text[:300]}")

    second = Browser()
    _, _, text = second.ask(record + "/auth/login")
    url, _, text = second.ask(form_of(text), {"username": name, "password": password})
    claim("the right password alone does not sign anybody in", 'name="otp"' in text and RECORD not in url, page(text))
    if key:
        wrong = f"{(int(code(key, int(time.time()) // 30)) + 1) % 1000000:06d}"
        url, _, text = second.ask(form_of(text), {"otp": wrong})
        claim("nor does it with a wrong code", RECORD not in url, url)
        # A code is good once: wait for one that has not been used.
        while int(time.time()) // 30 <= step:
            time.sleep(1)
        url, answer, text = second.ask(form_of(text), {"otp": code(key, int(time.time()) // 30)})
        claim("and it does with the right one", urllib.parse.urlsplit(url).hostname == RECORD and answer.status == 200, f"{url} {page(text)}")
        url, answer, text = second.ask(record + "/api/proxy/api/audit/verify")
        verified = answer.status == 200 and json.loads(text)
        claim("the record then accepts the sign-in service's word, over TLS", bool(verified), f"{answer.status} {text[:300]}")
        claim("its audit trail is intact, and has a key", bool(verified) and verified.get("intact") is True and verified.get("keyed") is True, text[:300])

    listing = inside("session-store", "sh", "-c", """export REDISCLI_AUTH="$(sed -n 's/^requirepass //p' /run/secrets/redis.conf)"
r="redis-cli --tls --cacert /run/secrets/ca.crt -h session-store"
$r --scan | while read -r k; do echo "KEY $k"; $r --raw get "$k"; done""").stdout
    claim("sessions are kept, and what is kept cannot be read", "KEY " in listing and name not in listing and "eyJ" not in listing, listing[:200])


NODE = "const s=require('net').connect({host:process.argv[1],port:+process.argv[2]});s.setTimeout(4000,()=>process.exit(3));s.on('connect',()=>process.exit(0));s.on('error',()=>process.exit(3))"


def separation():
    def from_ui(host, port):
        return inside("ui", "node", "-e", NODE, host, str(port)).returncode == 0

    def from_edge(host, port):
        return inside("edge", "nc", "-z", "-w", "4", host, str(port)).returncode == 0

    def from_identity(host, port):
        return inside("identity", "timeout", "5", "bash", "-c", f"exec 3<>/dev/tcp/{host}/{port}").returncode == 0

    claim("the screens reach the API and the session store", from_ui("api", 1241) and from_ui("session-store", 6379))
    claim("the edge reaches the screens and the sign-in service", from_edge("ui", 3000) and from_edge("identity", 8080))
    claim("the sign-in service reaches its own database", from_identity("identity-db", 5432))
    addresses = {}
    for service in ("clinical-db", "identity-db", "session-store"):
        networks = json.loads(run("podman", "inspect", f"{PROJECT}-{service}-1").stdout)[0]["NetworkSettings"]["Networks"]
        addresses[service] = [n["IPAddress"] for n in networks.values()]
    # By name and by address: a name that does not resolve is no barrier to whoever knows the number.
    ways = [
        ("the screens", from_ui, {"clinical-db": 5432, "identity-db": 5432}),
        ("the edge", from_edge, {"clinical-db": 5432, "identity-db": 5432, "session-store": 6379}),
        ("the sign-in service", from_identity, {"clinical-db": 5432, "session-store": 6379}),
    ]
    for who, reach, targets in ways:
        got = [f"{s} at {a}" for s, port in targets.items() for a in [s, *addresses[s]] if reach(a, port)]
        claim(f"{who} cannot reach {' or '.join(targets)}", not got, str(got))
    claim("the screens cannot reach the internet", not from_ui("1.1.1.1", 443))
    claim("the sign-in service cannot reach the internet", not from_identity("1.1.1.1", 443))


def database():
    for service, user, name in (("clinical-db", "ehr", "electronic_health_record"), ("identity-db", "keycloak", "keycloak")):

        def psql(options, sql="SELECT 1"):
            url = f"host={service} user={user} dbname={name} {options}"
            script = 'PGPASSWORD="$(cat /run/secrets/user_password)" exec psql "$1" -AtXc "$2"'
            return run("podman", "exec", f"{PROJECT}-{service}-1", "sh", "-c", script, "sh", url, sql)

        good = psql("sslmode=require")
        claim(f"{service} answers over TLS", good.stdout.strip() == "1", good.stderr[-300:])
        plain = psql("sslmode=disable")
        claim(f"{service} refuses a connection in the clear", plain.returncode != 0 and "no encryption" in plain.stderr, plain.stderr[-300:])
        old = psql("sslmode=require ssl_max_protocol_version=TLSv1.2")
        claim(f"{service} refuses TLS 1.2", old.returncode != 0 and "protocol version" in old.stderr, old.stderr[-300:])
        admin = "SELECT string_agg(DISTINCT version || ' ' || cipher, ', '), count(*) FROM pg_stat_ssl JOIN pg_stat_activity USING (pid) WHERE usename = '%s' AND client_addr IS NOT NULL" % user
        used = inside(service, "sh", "-c", 'PGPASSWORD="$(cat /run/secrets/admin_password)" exec psql -U postgres -AtXc "$1"', "sh", admin).stdout.strip()
        kinds, _, count = used.partition("|")
        claim(f"every connection that {user} holds uses TLS 1.3 with AES-256 ({count})", kinds == "TLSv1.3 TLS_AES_256_GCM_SHA384" and int(count or 0) > 0, used)
        role = psql("sslmode=require", "SELECT rolsuper OR rolcreaterole OR rolcreatedb OR rolbypassrls FROM pg_roles WHERE rolname = current_user")
        claim(f"{user} is not an administrator of {service}", role.stdout.strip() == "f", role.stdout + role.stderr[-200:])

    def settings_checked(mode, *more):
        url = f"postgres://ehr:x@clinical-db:5432/e?sslmode={mode}"
        out = run("podman", "run", "--rm", "--network", "none", "-e", f"DB_URL={url}", "-e", "EHR_KEYCLOAK_URL=https://i.example.test", "-e", "EHR_KEYCLOAK_REALM=ehr",
                  "-e", "EHR_KEYCLOAK_AUDIENCES=ehr-api", *more, API_IMAGE, "/app/electronic-health-record", "check")
        return out, out.stdout + out.stderr

    # A key for this check alone, not the deployment's: this container's settings can be read.
    throwaway = ("-e", f"EHR_INTEGRITY_MAC_KEY={os.urandom(32).hex()}")
    for mode, starts in (("verify-full", True), ("require", False), ("disable", False)):
        out, said = settings_checked(mode, *throwaway)
        claim(f"the API {'accepts' if starts else 'will not start with'} sslmode={mode}", (out.returncode == 0) is starts and (starts or "verify-full" in said), said[-400:])
    out, said = settings_checked("verify-full")
    claim("the API will not start without an audit key", out.returncode != 0 and "EHR_INTEGRITY_MAC_KEY" in said, said[-400:])


def secrets():
    names = run("podman", "ps", "-a", "--filter", f"label=com.docker.compose.project={PROJECT}", "--format", "{{.Names}}").stdout.split()
    shown = {n: run("podman", "inspect", n).stdout for n in names}
    held = [f for f in os.listdir(SERVER) if f.endswith(("password", "-key", "-url")) or f == "session-key"]
    leaks = [f"{f} in {n}" for f in held for n, text in shown.items() if secret(f) in text]
    claim(f"none of {len(held)} passwords and keys is in a container's settings", len(held) >= 11 and len(names) >= 8 and not leaks, str(leaks))
    # A Mac's shared folders let a container read a file whatever its mode, so what Linux would refuse is looked for here.
    shut = [f for f in os.listdir(SERVER) if not os.stat(os.path.join(SERVER, f)).st_mode & 0o004]
    kept = [d for d in (STATE, SERVER, os.path.join(STATE, "offline")) if os.path.isdir(d) and os.stat(d).st_mode & 0o077]
    claim("only you can open the directory that holds them, and in it each container can read its own", not shut and not kept, f"{shut} {kept}")
    given = {n: text for n, text in shown.items() if "/offline/" in text}
    claim("no container is given the offline keys", not given, str(list(given)))


def copies():
    example = ["sh", os.path.join(HERE, "example.sh")]
    environment = {**os.environ, "EHR_EXAMPLE_STATE": STATE}
    with tempfile.TemporaryDirectory() as d:
        copy = os.path.join(d, "copy")
        made = run(*example, "backup", copy, env=environment)
        claim("a copy of the clinical database is made", made.returncode == 0, made.stderr[-300:])
        if made.returncode != 0:
            return
        with open(copy, "rb") as f:
            data = bytearray(f.read())
        claim("it cannot be read as it is", b"PGDMP" not in data and b"audit_events" not in data and b"patient" not in data)
        opened = run(*example, "restore-check", copy, env=environment)
        rows = re.search(r"(\d+) rows", opened.stdout)
        claim("its key opens it, and it restores, audit trail included", opened.returncode == 0 and rows and int(rows.group(1)) > 0, (opened.stdout + opened.stderr)[-400:])
        data[len(data) // 2] ^= 1
        with open(copy + "2", "wb") as f:
            f.write(data)
        changed = run(*example, "restore-check", copy + "2", env=environment)
        claim("a copy with one bit changed is refused", changed.returncode != 0 and "did not open" in changed.stderr, (changed.stdout + changed.stderr)[-400:])


def disk():
    """Whether the data is on an encrypted disk is the machine's doing: said, and not counted."""
    where = run("podman", "volume", "inspect", f"{PROJECT}_clinical-data", "--format", "{{.Mountpoint}}").stdout.strip()
    if sys.platform == "linux" and shutil.which("lsblk") and shutil.which("findmnt"):
        device = run("findmnt", "-no", "SOURCE", "--target", where).stdout.strip().split("[")[0]
        kinds = run("lsblk", "-sno", "TYPE", device).stdout.split() if device else []
        if not kinds:
            print("note    whether the disk is encrypted is not known: the one that holds the data was not found")
            return
        print(f"note    the data is on {device}, which "
              + ("is encrypted (dm-crypt)" if "crypt" in kinds else "does NOT look encrypted: this example cannot do that for you"))
    else:
        print("note    whether the disk is encrypted was not looked at: only a Linux host's own disk can be, from here")


for part in (transport, sign_in, separation, database, secrets, copies, disk):
    part()
print(f"\n{len(failures)} failed" if failures else "\nall held")
sys.exit(1 if failures else 0)

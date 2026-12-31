# Runs inside the distribution. Modes: run (supervises one evaluation), list, show, report, file.
# Text from the application arrives on standard input, never as shell code.
import fcntl, json, os, re, shutil, signal, socket, sqlite3, subprocess, sys, threading, time
from datetime import datetime, timezone
from http.client import HTTPConnection
from pathlib import Path
from urllib.parse import quote, urlsplit

ROOT = Path.home() / ".local/share/fresta"
ALL = ROOT / "evaluations"
HOME = ROOT / "home"  # Strix gets its own, so the user's configuration is neither read nor changed.
COPY_LIMIT = 2 * 1024**3


def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def read(path):
    try:
        value = json.loads(path.read_text("utf-8"))
        return value if isinstance(value, dict) else {}
    except (OSError, ValueError):
        return {}


def write(path, value):
    beside = path.with_suffix(".tmp")
    beside.write_text(json.dumps(value, ensure_ascii=False, indent=2), "utf-8")
    beside.replace(path)


def supervised():
    """The evaluation whose supervisor is alive. The kernel drops the lock if it dies."""
    try:
        with open(ROOT / "lock") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError:
                return lock.read().strip()
    except OSError:
        pass
    return None


def run_directory(base):
    found = sorted(base.glob("strix_runs/*/run.json"), key=lambda p: p.stat().st_mtime)
    return found[-1].parent if found else None


def cost(record):
    """US dollars spent so far, as Strix counted them. Zero with local AI."""
    value = (record.get("llm_usage") or {}).get("cost")
    return float(value) if isinstance(value, (int, float)) else 0.0


def forget_environment():
    """Strix saves the environment it receives, and that may include the person's key."""
    (HOME / ".strix/cli-config.json").unlink(missing_ok=True)


def activity(run, names):
    items = []
    try:
        store = sqlite3.connect((run / ".state/agents.db").as_uri() + "?mode=ro", uri=True, timeout=1)
        try:
            rows = store.execute(
                "select id, session_id, created_at, message_data from agent_messages order by id desc limit 300"
            ).fetchall()
        finally:
            store.close()
    except sqlite3.Error:
        return items
    for number, agent, when, data in rows:
        try:
            message = json.loads(data)
            if message.get("type") != "function_call":
                continue
            arguments = json.loads(message.get("arguments") or "{}")
        except (ValueError, AttributeError):
            continue
        text = ""
        if isinstance(arguments, dict):
            text = next((arguments[k] for k in ("cmd", "title", "name", "task", "url") if isinstance(arguments.get(k), str)), "")
        items.append({"id": number, "agent": names.get(agent, ""), "when": str(when).replace(" ", "T") + "Z",
                      "tool": str(message.get("name", "")), "text": text[:300]})
        if len(items) == 40:
            break
    return items


def technical(base):
    """The end of what Strix printed, without colors and frames."""
    try:
        with open(base / "output.log", "rb") as log:
            log.seek(0, 2)
            log.seek(max(0, log.tell() - 32768))
            text = log.read().decode("utf-8", "replace")
    except OSError:
        return ""
    text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", text)
    lines = [re.sub(r"[\u2500-\u257f]+", " ", line).strip() for line in text.splitlines()]
    return "\n".join([line for line in lines if line][-40:])[-4000:]


def describe(base, alive, detailed):
    about, result = read(base / "evaluation.json"), read(base / "result.json")
    run = run_directory(base)
    record = read(run / "run.json") if run else {}
    agents = read(run / ".state/agents.json") if run else {}
    usage = record.get("llm_usage") or {}
    try:
        findings = json.loads((run / "vulnerabilities.json").read_text("utf-8")) if run else []
    except (OSError, ValueError):
        findings = []
    # Strix ends by itself at the spending limit. The progress is saved, so it counts as a stop.
    spent_out = bool(result) and bool(agents.get("budget_stopped")) and record.get("status") != "completed"
    # The same goes for the request limit, which free models reach every day.
    completeness = read(run / "coverage.json").get("completeness") if run and result else None
    refused = isinstance(completeness, dict) and completeness.get("exit_reason") == "rate_limited" and record.get("status") != "completed"
    names = {k: str(v) for k, v in (agents.get("names") or {}).items()}
    view = {
        "about": about,
        "supervised": alive == base.name,
        "strixStatus": str(record.get("status") or ""),
        "ended": bool(result),
        "stopped": bool(result.get("stopped")) or spent_out or refused,
        "outOfBudget": spent_out and not result.get("stopped"),
        "outOfRequests": refused and not result.get("stopped"),
        "outOfMemory": bool(result.get("outOfMemory")),
        "endedAt": result.get("endedAt") or record.get("end_time"),
        "hasSnapshot": bool(agents.get("statuses")),
        "findings": [{"id": str(f.get("id", "")), "title": str(f.get("title", "")), "severity": str(f.get("severity", ""))}
                     for f in findings if isinstance(f, dict)],
        "requests": int(usage.get("requests") or 0),
        "tokens": int(usage.get("total_tokens") or 0),
        "cost": cost(record),
        "agents": [{"name": n, "status": str((agents.get("statuses") or {}).get(k, ""))} for k, n in names.items()],
        "activity": [],
        "technical": "",
    }
    if detailed:
        view["activity"] = activity(run, names) if run else []
        if result and view["strixStatus"] != "completed":
            view["technical"] = str(result.get("problem") or technical(base))
    return view


TEXTS = ("title", "severity", "description", "impact", "target", "technical_analysis", "poc_description",
         "poc_script_code", "remediation_steps", "evidence", "assumptions", "counterevidence", "confidence",
         "severity_change_conditions", "fix_effort", "fix_verification", "cvss", "endpoint", "method", "cwe", "cve", "timestamp")
FILES = {"csv": "vulnerabilities.csv", "sarif": "findings.sarif", "json": "vulnerabilities.json"}


def text(source, name):
    value = source.get(name)
    return "" if value is None else str(value).strip()


def outside(name, value, base):
    """Strix calls this computer by a name that only exists inside its container.
    Evidence keeps it, because that is what was really observed."""
    if name not in ("target", "endpoint", "poc_description", "poc_script_code"):
        return value
    host = urlsplit(str(read(base / "evaluation.json").get("target", ""))).hostname
    return value.replace("host.docker.internal", host) if host in ("localhost", "127.0.0.1") else value


def number(value):
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def report(base, alive):
    """The full result. Models write these fields, so every type is forced."""
    run = run_directory(base)
    results = (read(run / "run.json").get("scan_results") or {}) if run else {}
    coverage = read(run / "coverage.json") if run else {}
    try:
        found = json.loads((run / "vulnerabilities.json").read_text("utf-8")) if run else []
    except (OSError, ValueError):
        found = []
    findings = []
    for item in found:
        if not isinstance(item, dict):
            continue
        dependency = item.get("dependency_metadata")
        dependency = dependency if isinstance(dependency, dict) else {}
        findings.append({
            "id": text(item, "id"), **{name: outside(name, text(item, name), base) for name in TEXTS},
            "package": " ".join(filter(None, (text(dependency, "package_name"), text(dependency, "installed_version")))),
            "fixed_version": text(dependency, "fixed_version"),
            "locations": [{"file": text(place, "file"), "line": number(place.get("start_line")),
                           "snippet": text(place, "snippet"), "before": text(place, "fix_before"), "after": text(place, "fix_after")}
                          for place in item.get("code_locations") or [] if isinstance(place, dict)]})
    return {
        "evaluation": describe(base, alive, False),
        "sections": {name: text(results, name) for name in ("executive_summary", "methodology", "technical_analysis", "recommendations")},
        "findings": findings,
        "coverage": [{"surface": text(entry, "surface"), "risk": text(entry, "risk_area"), "outcome": text(entry, "outcome"),
                      "evidence": text(entry, "evidence")} for entry in coverage.get("entries") or [] if isinstance(entry, dict)],
    }


def say(**value):
    print(json.dumps(value), flush=True)


class Stopped(Exception):
    pass


def copy_folder(windows_path, base, stop):
    source = Path(subprocess.check_output(["wslpath", "-u", windows_path], text=True).rstrip("\n"))
    target = base / "source" / (re.sub(r"[^\w.-]+", "-", source.name).strip("-.") or "projeto")
    copied = 0

    def copy(origin, destination):
        nonlocal copied
        if stop.is_set():
            raise Stopped
        copied += os.path.getsize(origin)
        if copied > COPY_LIMIT:
            raise ValueError("A pasta tem mais de 2 GB. Escolha só o código do projeto.")
        return shutil.copyfile(origin, destination)

    shutil.copytree(source, target, symlinks=True, copy_function=copy)
    return target


class Docker(HTTPConnection):
    def __init__(self):
        super().__init__("docker", timeout=30)

    def connect(self):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(30)
        self.sock.connect("/var/run/docker.sock")


def docker(method, path):
    link = Docker()
    try:
        link.request(method, path)
        return link.getresponse().read()
    finally:
        link.close()


def remove_containers(identifier):
    """Only containers carrying this evaluation's own label."""
    wanted = quote(json.dumps({"label": ["strix-run-id=" + identifier]}))
    try:
        for item in json.loads(docker("GET", "/containers/json?all=1&filters=" + wanted)):
            docker("DELETE", "/containers/" + item["Id"] + "?force=1&v=1")
    except (OSError, ValueError, KeyError, TypeError):
        pass


def signal_group(process, number):
    try:
        os.killpg(process.pid, number)
    except ProcessLookupError:
        pass


def finish(process):
    """Ctrl+C lets Strix save its progress; force is the last resort."""
    process.send_signal(signal.SIGINT)
    for number, patience in ((signal.SIGTERM, 45), (signal.SIGKILL, 10)):
        try:
            process.wait(patience)
            return
        except subprocess.TimeoutExpired:
            signal_group(process, number)
    process.wait()


def run():
    job = json.loads(sys.stdin.buffer.readline())
    identifier, base = job["id"], ALL / job["id"]
    stop, abandoned, short = threading.Event(), threading.Event(), threading.Event()

    def listen():
        # Any further line asks to stop. End of input means the application is gone.
        line = sys.stdin.buffer.readline()
        if not line:
            abandoned.set()
        elif line.strip() == b"memory":
            short.set()
        stop.set()

    threading.Thread(target=listen, daemon=True).start()
    os.umask(0o077)
    ALL.mkdir(parents=True, exist_ok=True)
    lock = open(ROOT / "lock", "a+")
    for attempt in range(30):
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            time.sleep(0.1)  # A listing holds it for an instant.
    else:
        say(error="busy")
        return
    lock.truncate(0)
    lock.write(identifier)
    lock.flush()

    previous = run_directory(base)
    if job["resume"]:
        about = read(base / "evaluation.json")
        if not about or previous is None:
            say(error="unknown")
            return
        about.update(model=job["model"], resumedAt=now())
    else:
        base.mkdir()
        about = {**job["about"], "createdAt": now()}
    write(base / "evaluation.json", about)
    (base / "result.json").unlink(missing_ok=True)

    process, problem = None, ""
    try:
        if job["resume"]:
            arguments = ["--resume", previous.name]
        else:
            target = about["target"]
            language = " Write every finding and the final report in Brazilian Portuguese. Keep code, payloads and evidence unchanged."
            scope = "Authorized scope: only " + target + ". Do not test, scan or contact any other host."
            if about["kind"] == "folder":
                say(phase="copying")
                target = str(copy_folder(target, base, stop))
                scope = "Authorized scope: only the source code provided. Do not test, scan or contact third-party hosts."
            notes = about.get("notes")
            arguments = ["--target", target, "--scan-mode", about["mode"],
                         "--instruction", scope + language + ("\n\n" + notes if notes else "")]
        if stop.is_set():
            raise Stopped
        remove_containers(identifier)
        HOME.mkdir(exist_ok=True)
        forget_environment()  # An old address must not survive either.
        if job.get("budget"):
            # Strix counts the whole evaluation, so resuming adds to what was already spent.
            spent = cost(read(previous / "run.json")) if job["resume"] else 0
            arguments += ["--max-budget", format(spent + job["budget"], ".4f")]
        environment = {"PATH": "/usr/local/bin:/usr/bin:/bin", "LANG": "C.UTF-8", "HOME": str(HOME),
                       "STRIX_RUN_ID": identifier, "DOCKER_HOST": "unix:///var/run/docker.sock", **job["environment"]}
        with open(base / "output.log", "wb") as log:
            process = subprocess.Popen(
                [job["strix"], "--non-interactive", *arguments], cwd=base, env=environment,
                stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
                preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
        last = None
        while process.poll() is None and not stop.wait(1):
            forget_environment()  # The running process already has it in memory.
            view = describe(base, identifier, True)
            if view != last:
                say(phase="running", evaluation=view)
                last = view
        if process.poll() is None:
            say(phase="stopping")
            finish(process)
    except Stopped:
        pass
    except (OSError, ValueError, shutil.Error, subprocess.SubprocessError) as error:
        problem = str(error)[:2000] or type(error).__name__
    finally:
        if process:
            if process.poll() is None:
                finish(process)
            signal_group(process, signal.SIGKILL)
        forget_environment()
        remove_containers(identifier)
        # Without a result the evaluation shows as interrupted, which is what happened.
        if not abandoned.is_set():
            write(base / "result.json", {"exitCode": process.returncode if process else None,
                                         "stopped": stop.is_set(), "outOfMemory": short.is_set(), "endedAt": now(), "problem": problem})


def main():
    mode = sys.argv[1]
    if mode == "run":
        run()
        return
    alive = supervised()
    if mode in ("report", "file"):
        base = ALL / sys.argv[2]
        run_path = run_directory(base)
        if mode == "report":
            say(report=report(base, alive) if (base / "evaluation.json").is_file() else None)
        else:
            path = run_path / FILES[sys.argv[3]] if run_path else None
            say(content=path.read_text("utf-8") if path and path.is_file() else None)
    elif mode == "show":
        base = ALL / sys.argv[2]
        say(evaluations=[describe(base, alive, True)] if (base / "evaluation.json").is_file() else [])
    else:
        found = sorted((p.parent for p in ALL.glob("*/evaluation.json")), reverse=True)
        say(evaluations=[describe(base, alive, False) for base in found])


main()

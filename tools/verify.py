#!/usr/bin/env python3
"""Build, test and run every Rattle target with the pinned compiler, on x86-64 Linux.

The list below is the whole verification surface. A target passes only if it does what
the list says: "proved" builds with proofs on, "unproved" and "compiled" build and prove
nothing, "answers" is proved and then gives the replies in printshop/transcripts, "tested" passes its tests, "ran" runs, "rejected" compiles and then fails its
proof with the stated text, and "refused" does not compile and says the stated text. Results go to records/verified.json and build/*.log.

Usage: python3 tools/verify.py [--only SUBSTRING] [--any-compiler]

--any-compiler accepts a compiler of your own built from RATTLE_COMMIT. Its results go to
build/verified-local.json, so they never replace the pinned compiler's records.
"""
import datetime, hashlib, json, os, pathlib, re, shutil, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
# SHA-256 of rattle/build/rattle made from RATTLE_COMMIT (records/rattle-run-results.md).
COMPILER_SHA = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
APP = "printshop/rattle-app"
TRANSCRIPTS = ROOT / "printshop/transcripts"

def _targets():
    t = {}
    def add(name, workspace, expected, command, text=None):
        t[name] = (workspace, expected, text, command)
    for path in ("intro/midpoint", "intro/normalize", "ch02/debit", "ch09/append", "ch13/prefix",
                 "ch17/move_pages", "ch20/running", "ch14/totals", "ch14/report"):
        name = f"examples/{path}"
        if (ROOT / name / "BUILD.bazel").is_file():
            add(name, ".", "proved", ["build", f"//{name}:{path.split('/')[1]}"])
    for path in ("ch05/constants", "ch05/edges", "ch07/bounds", "ch08/slots", "ch10/countdown", "ch12/cards",
                 "ch14/mixed", "ch16/frugal", "ch17/nested", "ch18/block"):
        name = f"examples/{path}"
        if (ROOT / name / "BUILD.bazel").is_file():
            add(name, ".", "proved", ["build", f"//{name}:{path.split('/')[1]}"])
    for path in ("ch02/caller", "ch07/fallible", "ch08/ticket", "ch13/recurse", "ch17/cancel", "ch20/lanes",
                 "ch17/channel", "ch20/assembly"):
        name = f"examples/{path}"
        if (ROOT / name / "BUILD.bazel").is_file():
            add(name, ".", "proved", ["build", f"//{name}:{path.split('/')[1]}"])
    for path, text in (("ch02/caller_weak", "goal debit-requires"), ("ch12/hostile", "goal returns"),
                       ("ch13/recurse_broken", "goal print_all-smaller")):
        name = f"examples/{path}"
        if (ROOT / name / "BUILD.bazel").is_file():
            add(name, ".", "rejected", ["build", f"//{name}:{path.split('/')[1]}"], text)
    for variant, expected, text in (("two_jobs", "proved", None), ("two_jobs_weak", "rejected", "goal debit-requires")):
        name = f"examples/ch02/{variant}"
        if (ROOT / name / "BUILD.bazel").is_file():
            add(name, ".", expected, ["build", f"//{name}:{variant}"], text)
    add("examples/ch04/hole", ".", "refused", ["build", "//examples/ch04/hole:hole"], "this hole needs")
    add("examples/ch08/ticket_broken", ".", "refused",
        ["build", "//examples/ch08/ticket_broken:ticket_broken"], "a value that can't be dropped is lost here")
    add("examples/ch07/bounds_broken", ".", "rejected",
        ["build", "//examples/ch07/bounds_broken:bounds_broken"], "goal share-ends")
    add("examples/ch02/debit_broken", ".", "rejected",
        ["build", "//examples/ch02/debit_broken:debit_broken"], "args.pages ≤ args.available")

    add(f"{APP}/printshop:code", APP, "compiled", ["build", "--output_groups=code", "//printshop:printshop"])
    add(f"{APP}/printshop", APP, "proved", ["build", "//printshop:printshop"])
    add(f"{APP}/printshop:test", APP, "tested", ["test", "--test_output=errors", "//printshop:printshop_test"])
    add(f"{APP}/printshop:run", APP, "ran", ["run", "//printshop:printshop"])
    # The command-line shop: proved, and then it must give the replies in printshop/transcripts.
    add(f"{APP}/printshop:shop", APP, "answers", ["build", "//printshop:printshop.shop"])
    add(f"{APP}/printshop:o3", APP, "proved", ["build", "//printshop:printshop.o3"])
    add(f"{APP}/dialect", APP, "proved", ["build", "//dialect:dialect"])
    add(f"{APP}/ffi", APP, "unproved", ["build", "//ffi:ffi"])
    add(f"{APP}/ffi:run", APP, "unproved", ["run", "//ffi:ffi"])
    for control, text in (("debit", "args.pages ≤ args.available"), ("shortcut", "receipt"),
                          ("lazy", "accepted"), ("midpoint", "args.low + args.high")):
        add(f"{APP}/broken/{control}", APP, "rejected", ["build", f"//broken/{control}:{control}"], text)
    for stage in sorted((ROOT / "printshop/checkpoints").glob("stage*/rattle-app")):
        workspace = stage.relative_to(ROOT).as_posix()
        add(f"{workspace}/printshop", workspace, "proved", ["build", "//printshop:printshop"])
        add(f"{workspace}/printshop:test", workspace, "tested", ["test", "--test_output=errors", "//printshop:printshop_test"])
        add(f"{workspace}/printshop:run", workspace, "ran", ["run", "//printshop:printshop"])
    return t

TARGETS = _targets()

def package_dir(name):
    return ROOT / name.split(":")[0]

def crate_hash(name):
    """Hash everything a result depends on: compiler, toolchain files, sources and local dependencies."""
    workspace = ROOT / TARGETS[name][0]
    h = hashlib.sha256((ROOT / "RATTLE_COMMIT").read_bytes().strip() + COMPILER_SHA.encode())
    h.update(json.dumps(TARGETS[name], ensure_ascii=False).encode())
    h.update(b"evidence-schema-2")
    todo, seen = [package_dir(name)], set()
    files = [workspace / f for f in ("MODULE.bazel", ".bazelrc", ".bazelversion")]
    files += [ROOT / "tools/verify.py", ROOT / "tools/ci_setup.sh"]
    while todo:
        package = todo.pop()
        if package in seen:
            continue
        seen.add(package)
        files += sorted(f for f in package.rglob("*") if f.is_file())
        build = package / "BUILD.bazel"
        if build.exists():
            todo += [workspace / dep for dep in re.findall(r'"//([^":]+)', build.read_text(encoding="utf-8"))
                     if (workspace / dep).is_dir()]
    if TARGETS[name][1] == "answers":
        files += [ROOT / "printshop/model/lifecycle_v02.py"]
        files += sorted(TRANSCRIPTS.glob("*.txt")) + sorted(TRANSCRIPTS.glob("*.out")) + sorted(TRANSCRIPTS.glob("*.status"))
    for f in files:
        if f.is_file():
            h.update(f.relative_to(ROOT).as_posix().encode())
            h.update(f.read_bytes().replace(b"\r\n", b"\n"))
    return h.hexdigest()

def bazel(workspace, command):
    try:
        done = subprocess.run(["bazel", command[0], *command[1:]], cwd=ROOT / workspace,
                              capture_output=True, text=True, errors="replace", timeout=5400)
    except subprocess.TimeoutExpired:
        return 124, "TIMEOUT"
    return done.returncode, done.stdout + done.stderr

def check_toolchain(any_compiler=False):
    pinned = (ROOT / "RATTLE_COMMIT").read_text().strip()
    for workspace in sorted({v[0] for v in TARGETS.values()}):
        module = (ROOT / workspace / "MODULE.bazel").read_text(encoding="utf-8")
        rattle = (ROOT / workspace / re.search(r'path = "([^"]+)"', module)[1]).resolve()
        head = subprocess.run(["git", "-C", str(rattle.parent), "rev-parse", "HEAD"],
                              capture_output=True, text=True).stdout.strip()
        if head != pinned:
            sys.exit(f"{rattle.parent} is at '{head}', but the book pins {pinned}")
        dirty = subprocess.run(["git", "-C", str(rattle.parent), "status", "--porcelain", "--untracked-files=no"],
                               capture_output=True, text=True, check=True).stdout
        if dirty.strip():
            sys.exit(f"{rattle.parent} has modified tracked upstream files")
        compiler = rattle / "build/rattle"
        if not compiler.is_file() or not any_compiler and hashlib.sha256(compiler.read_bytes()).hexdigest() != COMPILER_SHA:
            sys.exit(f"{compiler} is not the pinned compiler")

FIXTURES = {"bad-line", "empty", "lifecycle", "refusals", "replies", "unicode-space"}

def transcript_files():
    for suffix in (".txt", ".out", ".status"):
        found = {p.stem for p in TRANSCRIPTS.glob("*" + suffix)}
        if found != FIXTURES:
            raise ValueError(f"transcript {suffix}: missing={FIXTURES-found}, extra={found-FIXTURES}")
    scripts = sorted(TRANSCRIPTS.glob("*.txt"))
    for script in scripts:
        if script.with_suffix(".status").read_text().strip() not in ("0", "2"):
            raise ValueError(f"invalid expected status for {script.name}")
    return scripts

def file_hash(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def record_valid(name, record, *, exact=False):
    # Historical source evidence is distinct from a current-run release attestation.
    if not isinstance(record, dict):
        return False
    if (record.get("schema") != 2 or record.get("hash") != crate_hash(name)
            or record.get("result") != TARGETS[name][1] or record.get("compiler") != COMPILER_SHA
            or record.get("upstream") != (ROOT / "RATTLE_COMMIT").read_text().strip()
            or not re.fullmatch(r"[0-9a-f]{40}", str(record.get("commit", "")))
            or not re.fullmatch(r"[0-9a-f]{64}", str(record.get("log_sha256", "")))
            or not re.fullmatch(r"[1-9][0-9]*", str(record.get("run", "")))
            or not re.fullmatch(r"[1-9][0-9]*", str(record.get("attempt", "")))):
        return False
    try:
        date = datetime.date.fromisoformat(record["date"])
        if date > datetime.date.today() or date.year < 2026:
            return False
    except (KeyError, TypeError, ValueError):
        return False
    if exact:
        if (not os.environ.get("GITHUB_RUN_ID") or record["run"] != os.environ.get("GITHUB_RUN_ID")
                or record["attempt"] != os.environ.get("GITHUB_RUN_ATTEMPT")
                or record["commit"] != os.environ.get("GITHUB_SHA")):
            return False
        log = ROOT / "build" / (re.sub(r"[/:]", "_", name) + ".log")
        return log.is_file() and file_hash(log) == record["log_sha256"]
    return True

def proof_policy(name):
    expected = TARGETS[name][1]
    if expected not in {"proved", "answers", "tested", "ran", "rejected"}:
        return True
    # Check all rules in a verified package, ignoring commented teaching examples.
    build = package_dir(name) / "BUILD.bazel"
    policy = re.sub(r"(?m)#.*$", "", build.read_text(encoding="utf-8"))
    return not re.search(r"\bproved\s*=\s*False\b|\b(?:unproved|axioms)\s*=", policy)

def run(name):
    """Return (passed, log)."""
    workspace, expected, text, command = TARGETS[name]
    if not proof_policy(name):
        return False, "unexpected proof exclusion or disabled proof mode"
    if expected == "answers":
        code, log = bazel(workspace, command)
        if code:
            return False, log
        try:
            scripts = transcript_files()
        except ValueError as e:
            return False, f"{e}\n{log}"
        for script in scripts:
            try:
                with script.open("rb") as lines:
                    got = subprocess.run([str(ROOT / workspace / "bazel-bin/printshop/printshop.shop")],
                                         stdin=lines, capture_output=True, text=True, timeout=120)
            except (OSError, subprocess.TimeoutExpired) as e:
                return False, f"{script.name}: {e}\n{log}"
            status = int(script.with_suffix(".status").read_text().strip())
            if (got.stdout != script.with_suffix(".out").read_text(encoding="utf-8")
                    or got.returncode != status or got.stderr):
                return False, f"error: {script.name}: exit {got.returncode} (expected {status}), stderr={got.stderr!r}, stdout={got.stdout!r}\n{log}"
            log += f"\nPASS transcript {script.name}: stdout, stderr and exit {status}\n"
        # Run the independent model against the actual built endpoint.
        model = subprocess.run([sys.executable, str(ROOT / "printshop/model/lifecycle_v02.py"),
                                "--shop", str(ROOT / workspace / "bazel-bin/printshop/printshop.shop")],
                               capture_output=True, text=True, timeout=1200)
        log += model.stdout + model.stderr
        return model.returncode == 0, log
    if expected == "refused":   # it must not compile, and for the stated reason
        code, log = bazel(workspace, command)
        return code not in (0, 124) and text in log, log
    if expected != "rejected":
        code, log = bazel(workspace, command)
        return code == 0, log
    # A control counts only if its code compiles and the proof then fails for the stated reason.
    code, log = bazel(workspace, ["build", "--output_groups=code", command[1]])
    if code:
        return False, "the code does not compile, so it tests nothing\n" + log
    code, log = bazel(workspace, command)
    return code not in (0, 124) and text in log, log

def first_errors(log, limit=30):
    lines = log.split("\n")
    for i, line in enumerate(lines):
        if re.search(r"^(error|ERROR|STOP)|panicked|TIMEOUT|: error", line):
            return "\n".join(lines[i:i + limit])
    return "\n".join(lines[-limit:])

def main(argv):
    only = argv[argv.index("--only") + 1] if "--only" in argv else ""
    any_compiler = "--any-compiler" in argv
    selected = [n for n in TARGETS if only in n]
    if not selected:
        sys.exit("No matching Rattle targets")
    check_toolchain(any_compiler)
    (ROOT / "build").mkdir(exist_ok=True)
    (ROOT / "records").mkdir(exist_ok=True)
    store = ROOT / ("build/verified-local.json" if any_compiler else "records/verified.json")
    records = json.loads(store.read_text(encoding="utf-8")) if store.exists() else {}
    records = {k: v for k, v in records.items() if k in TARGETS} if only else {}
    summary, failed, previous = [], [], None
    for name in selected:
        # Each workspace has its own build cache, and keeping them all fills a CI runner's disk.
        if previous not in (None, TARGETS[name][0]):
            subprocess.run(["bazel", "clean", "--expunge"], cwd=ROOT / previous, capture_output=True)
        previous = TARGETS[name][0]
        passed, log = run(name)
        path = ROOT / "build" / (re.sub(r"[/:]", "_", name) + ".log")
        path.write_text(log, encoding="utf-8")
        expected = TARGETS[name][1]
        records.pop(name, None)
        if passed:
            records[name] = {"schema": 2, "hash": crate_hash(name), "result": expected,
                             "upstream": (ROOT / "RATTLE_COMMIT").read_text().strip(),
                             "commit": os.environ.get("GITHUB_SHA", "local"),
                             "attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "local"),
                             "log_sha256": file_hash(path),
                             "date": datetime.date.today().isoformat(), "compiler": "local" if any_compiler else COMPILER_SHA,
                             "run": os.environ.get("GITHUB_RUN_ID", "local")}
        else:
            failed.append(name)
        line = f"{'PASS' if passed else 'FAIL'}  {name}  (expected: {expected})"
        summary.append(line)
        print(line, flush=True)
        print(f"      disk free: {shutil.disk_usage(ROOT).free >> 30} GB", flush=True)
        if not passed:
            print(first_errors(log), flush=True)
        store.write_text(json.dumps(records, indent=2) + "\n", encoding="utf-8")
    summary.append(f"{len(summary) - len(failed)} passed, {len(failed)} failed")
    print("\n".join(summary))
    (ROOT / "build/summary.txt").write_text("\n".join(summary) + "\n", encoding="utf-8")
    return 1 if failed else 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

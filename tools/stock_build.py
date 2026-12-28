#!/usr/bin/python3 -I
"""Compiles Trailbrake's crates, programs and tests with stock Rust in dependency order, in parallel, with content caching.

    tools/stock_build.py --out DIR [OPTION]... --crate NAME:FOLDER... [--program NAME:FOLDER...] [--test-program NAME:FOLDER:ROOT...]

Every artifact (`.rlib`, test binary, program) is keyed by SHA-256 of:
  - `rustc --version --verbose` and all compiler flags
  - every file under the package's `src/` (and `stock.py` if present), plus any extra files from `dep-info`
  - the SHA-256 of every dependency `.rlib` (direct and transitive) and any linked `.o`/`.a` files

So a cache hit is guaranteed to produce the same binary as a fresh build, and every worktree on the machine shares
`~/.cache/trailbrake/stock-cache` (unless `STOCK_CACHE=off` or `--cache off` is given). Test binaries are cached only
for compilation; when `--tests` is set, every test binary still runs on every invocation, with the slowest test suites
scheduled first.
"""
import argparse
import concurrent.futures
import hashlib
import heapq
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

CACHE_VERSION = "v1"
TOP = Path(__file__).resolve().parents[1]
# Run the slowest test suites first so they overlap with compiling and running the rest.
SLOW_TESTS = {
    "racecraft": 0,
    "host": 1,
    "sim": 2,
    "stewards": 3,
    "track": 4,
    "chassis": 5,
    "powertrain": 6,
    "driver": 7,
    "race": 8,
}


def sha256_file(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        while chunk := file.read(1 << 16):
            digest.update(chunk)
    return digest.hexdigest()


def copy_atomic(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    fresh = target.with_name(f".{target.name}.tmp-{os.getpid()}-{id(target)}")
    try:
        try:
            subprocess.run(["cp", "--reflink=auto", str(source), str(fresh)], check=True, stderr=subprocess.DEVNULL)
        except (OSError, subprocess.CalledProcessError):
            shutil.copy2(source, fresh)
        os.replace(fresh, target)
    except BaseException:
        fresh.unlink(missing_ok=True)
        raise


def rustc_version():
    out = subprocess.run(["rustc", "--version", "--verbose"], check=True, capture_output=True, text=True)
    return out.stdout.strip()


def parse_build_deps(package_dir, pkg_to_crate, own_name):
    """Direct dependency crate names from BUILD.bazel, split into (normal_deps, test_deps)."""
    build_file = package_dir / "BUILD.bazel"
    if not build_file.exists():
        return None, None
    text = re.sub(r"#.*", "", build_file.read_text())

    def labels_in(attr):
        found = set()
        for block in re.findall(rf"\b{attr}\s*=\s*\[(.*?)\]", text, re.S):
            for pkg in re.findall(r'"//([^":]+)(?::[^"]*)?"', block):
                if pkg in pkg_to_crate and pkg_to_crate[pkg] != own_name:
                    found.add(pkg_to_crate[pkg])
        return found

    normal = labels_in("deps")
    # Some packages (like simlab/BUILD.bazel) put deps in `_DEPS = [...]` and pass `deps = _DEPS`.
    for block in re.findall(r"\b_DEPS\s*=\s*\[(.*?)\]", text, re.S):
        for pkg in re.findall(r'"//([^":]+)(?::[^"]*)?"', block):
            if pkg in pkg_to_crate and pkg_to_crate[pkg] != own_name:
                normal.add(pkg_to_crate[pkg])
    test_only = labels_in("test_deps")
    return normal, normal | test_only


def hash_package_sources(package_dir, root_rel):
    """Deterministic digest of root_rel, every file under package_dir/src, and package_dir/stock.py."""
    digest = hashlib.sha256()
    seen = set()

    def add_file(path, label):
        real = path.resolve()
        if real in seen or not path.is_file():
            return
        seen.add(real)
        digest.update(label.encode() + b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")

    add_file(package_dir / "stock.py", "stock.py")
    add_file(package_dir / root_rel, root_rel)
    src_dir = package_dir / "src"
    if src_dir.is_dir():
        for path in sorted(p for p in src_dir.rglob("*") if p.is_file()):
            add_file(path, path.relative_to(package_dir).as_posix())
    return digest.hexdigest()


def parse_dep_info(dep_file, root_dir, tmp_dir):
    """Extra input files outside root_dir/src referenced by rustc's dep-info file."""
    if not dep_file.exists():
        return []
    text = dep_file.read_text(errors="replace")
    # Dep-info lines have `target: dep1 dep2 ...`; handle backslash-escaped spaces.
    first_line = text.splitlines()[0] if text else ""
    _, _, rhs = first_line.partition(": ")
    tokens = re.findall(r"(?:\\.|[^\s\\])+", rhs)
    src_prefix = (root_dir / "src").resolve()
    tmp_prefix = tmp_dir.resolve()
    extras = []
    for tok in tokens:
        raw = tok.replace("\\ ", " ")
        p = Path(raw)
        if not p.is_absolute():
            p = (TOP / p).resolve()
        else:
            p = p.resolve()
        if not p.is_file():
            continue
        # Ignore temporary generated files (already covered by stock.py + src/ hash) and files under root_dir/src.
        skip = False
        for prefix in (src_prefix, tmp_prefix):
            try:
                p.relative_to(prefix)
                skip = True
                break
            except ValueError:
                pass
        if skip:
            continue
        try:
            rel = p.relative_to(TOP.resolve()).as_posix()
            extras.append((rel, p))
        except ValueError:
            pass
    return sorted(set(extras))


def default_cache_dir(out_dir):
    env = os.environ.get("STOCK_CACHE", "")
    if env == "off":
        return None
    if env:
        candidate = Path(env)
    else:
        candidate = Path.home() / ".cache/trailbrake/stock-cache"
    try:
        candidate.mkdir(parents=True, exist_ok=True)
        probe = candidate / f".probe-{os.getpid()}"
        probe.write_bytes(b"")
        probe.unlink(missing_ok=True)
        return candidate
    except OSError:
        local = out_dir / ".stock-cache"
        local.mkdir(parents=True, exist_ok=True)
        return local


class Builder:
    def __init__(self, out_dir, cache_dir, flags, extra_link_files, jobs):
        self.out_dir = out_dir
        self.cache_dir = cache_dir
        self.flags = flags
        self.extra_link_files = extra_link_files
        self.jobs = jobs
        self.compiler = rustc_version()
        self.is_windows = any(f.startswith("x86_64-pc-windows") for f in flags)
        self.rlib_hashes = {}
        self.extra_link_hashes = [(str(p), sha256_file(p)) for p in extra_link_files if p.is_file()]
        self.cache_hits = 0
        self.cache_misses = 0

    def exe_suffix(self):
        return ".exe" if self.is_windows else ""

    def load_preexisting(self):
        for rlib in sorted(self.out_dir.glob("lib*.rlib")):
            name = rlib.name.removeprefix("lib").removesuffix(".rlib")
            self.rlib_hashes[name] = sha256_file(rlib)

    def make_key(self, kind, name, pkg_dir, root_rel, dep_closure, extra_flags):
        digest = hashlib.sha256()
        payload = {
            "v": CACHE_VERSION,
            "kind": kind,
            "name": name,
            "root": root_rel,
            "compiler": self.compiler,
            "flags": self.flags + extra_flags,
            "src": hash_package_sources(pkg_dir, root_rel),
            "deps": sorted((d, self.rlib_hashes[d]) for d in dep_closure),
            "links": self.extra_link_hashes if kind != "rlib" else [],
        }
        digest.update(json.dumps(payload, sort_keys=True).encode())
        return digest.hexdigest()

    def try_restore(self, key, target_path):
        if not self.cache_dir:
            return False
        bucket = self.cache_dir / key[:2]
        cached = bucket / key
        meta_path = bucket / f"{key}.json"
        if not cached.is_file() or not meta_path.is_file():
            return False
        try:
            meta = json.loads(meta_path.read_text())
            for rel, expected_hash in meta.get("extras", []):
                p = TOP / rel
                if not p.is_file() or sha256_file(p) != expected_hash:
                    return False
        except (OSError, ValueError):
            return False
        copy_atomic(cached, target_path)
        return True

    def store_cache(self, key, built_path, extras):
        if not self.cache_dir:
            return
        bucket = self.cache_dir / key[:2]
        bucket.mkdir(parents=True, exist_ok=True)
        copy_atomic(built_path, bucket / key)
        meta = {"extras": [(rel, sha256_file(p)) for rel, p in extras]}
        meta_tmp = bucket / f".{key}.json.tmp-{os.getpid()}"
        meta_tmp.write_text(json.dumps(meta))
        os.replace(meta_tmp, bucket / f"{key}.json")

    def compile_one(self, kind, name, pkg_dir, root_rel, direct_deps, dep_closure, extra_flags, target_path):
        key = self.make_key(kind, name, pkg_dir, root_rel, dep_closure, extra_flags)
        if self.try_restore(key, target_path):
            self.cache_hits += 1
            if kind == "rlib":
                self.rlib_hashes[name] = sha256_file(target_path)
            return

        self.cache_misses += 1
        with tempfile.TemporaryDirectory(prefix=f"stock-{name}-", dir=self.out_dir) as tmp:
            tmp_dir = Path(tmp)
            root = pkg_dir / root_rel
            stock_py = pkg_dir / "stock.py"
            if kind != "program" and root_rel == "src/stock.rs" and stock_py.exists():
                gen_dir = tmp_dir / "gen"
                subprocess.run([str(stock_py), str(gen_dir)], check=True, cwd=TOP)
                root = gen_dir / "stock.rs"

            out_tmp = tmp_dir / target_path.name
            dep_file = tmp_dir / f"{name}.d"
            cmd = ["rustc", *self.flags, *extra_flags, "-L", str(self.out_dir)]
            for dep in sorted(direct_deps):
                cmd += ["--extern", f"{dep}={self.out_dir / f'lib{dep}.rlib'}"]
            if kind == "rlib":
                cmd += ["--crate-type", "rlib"]
            elif kind == "test":
                cmd += ["--test"]
            cmd += [
                "--crate-name", name,
                "--emit=dep-info=" + str(dep_file) + ",link=" + str(out_tmp),
                str(root),
            ]
            done = subprocess.run(cmd, cwd=TOP, capture_output=True, text=True)
            if done.stderr:
                sys.stderr.write(done.stderr)
            if done.stdout:
                sys.stdout.write(done.stdout)
            if done.returncode != 0:
                raise RuntimeError(f"rustc failed for {kind} {name} (exit {done.returncode})")
            extras = parse_dep_info(dep_file, pkg_dir, tmp_dir)
            copy_atomic(out_tmp, target_path)
            self.store_cache(key, target_path, extras)
            if kind == "rlib":
                self.rlib_hashes[name] = sha256_file(target_path)


def run_test_binary(path):
    done = subprocess.run([str(path), "--quiet"], cwd=TOP, capture_output=True, text=True)
    output = done.stdout + done.stderr
    if done.returncode != 0:
        raise RuntimeError(f"{path} failed:\n{output}")
    summary = next((line for line in output.splitlines() if line.startswith("test result")), "ok")
    print(f"{path.name}: {summary}", flush=True)


def transitive_closure(start_deps, dep_map):
    seen, stack = set(), list(start_deps)
    while stack:
        d = stack.pop()
        if d in seen:
            continue
        seen.add(d)
        stack.extend(dep_map.get(d, ()))
    return seen


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--cache", default=None)
    parser.add_argument("--jobs", type=int, default=int(os.environ.get("STOCK_JOBS", min(8, os.cpu_count() or 4))))
    parser.add_argument("--tests", action="store_true")
    parser.add_argument("--flag", action="append", default=[])
    parser.add_argument("--lib-flag", action="append", default=[])
    parser.add_argument("--link-arg-file", action="append", default=[], type=Path)
    parser.add_argument("--crate", action="append", default=[])
    parser.add_argument("--program", action="append", default=[])
    parser.add_argument("--test-program", action="append", default=[])
    args = parser.parse_args()

    out_dir = args.out.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    if args.cache == "off":
        cache_dir = None
    elif args.cache:
        cache_dir = Path(args.cache)
        cache_dir.mkdir(parents=True, exist_ok=True)
    else:
        cache_dir = default_cache_dir(out_dir)

    builder = Builder(out_dir, cache_dir, args.flag, args.link_arg_file, max(1, args.jobs))
    builder.load_preexisting()
    preexisting = set(builder.rlib_hashes.keys())

    # Parse crates in caller's topological order.
    crate_list = []
    pkg_to_crate = {}
    for spec in args.crate:
        name, folder = spec.split(":", 1)
        crate_list.append((name, TOP / folder))
        pkg_to_crate[folder] = name

    # Also know all sim/ and game/ crates' package paths and deps if they are pre-existing (e.g. tools/windows/build).
    pre_pkg = {}
    for list_file in ("sim/stock.sh", "tools/windows/build"):
        list_path = TOP / list_file
        if not list_path.exists():
            continue
        m = re.search(r"crates=\((.*?)\)", list_path.read_text(), re.S)
        if m:
            for tok in m.group(1).split():
                if ":" in tok:
                    c, f = tok.split(":", 1)
                    pkg_to_crate.setdefault(f, c)
                    pre_pkg.setdefault(c, TOP / f)

    # Build exact DAG for libraries (including transitive deps of pre-existing crates).
    dep_map = {}
    for c in preexisting:
        if c in pre_pkg:
            normal, _ = parse_build_deps(pre_pkg[c], pkg_to_crate, c)
            if normal is not None:
                dep_map[c] = normal & preexisting
    test_dep_map = {}
    order_so_far = set(preexisting)
    for name, pkg_dir in crate_list:
        normal, with_tests = parse_build_deps(pkg_dir, pkg_to_crate, name)
        if normal is None:
            normal = set(order_so_far)
            with_tests = set(order_so_far)
        else:
            # Restrict to crates available in this build or pre-existing.
            valid = order_so_far | {c for c, _ in crate_list}
            normal = normal & valid
            with_tests = with_tests & valid
        dep_map[name] = normal
        test_dep_map[name] = with_tests
        order_so_far.add(name)

    # Parse programs and standalone test programs.
    programs = []
    all_available = set(preexisting) | {c for c, _ in crate_list}
    for spec in args.program:
        parts = spec.split(":")
        name, folder = parts[0], parts[1]
        root_rel = parts[2] if len(parts) > 2 else "src/main.rs"
        pkg_dir = TOP / folder
        deps, _ = parse_build_deps(pkg_dir, pkg_to_crate, name)
        deps = (deps & all_available) if deps is not None else set(all_available)
        programs.append(("program", name, pkg_dir, root_rel, deps))

    test_programs = []
    for spec in args.test_program:
        parts = spec.split(":")
        name, folder, root_rel = parts[0], parts[1], parts[2]
        pkg_dir = TOP / folder
        _, deps = parse_build_deps(pkg_dir, pkg_to_crate, name)
        deps = (deps & all_available) if deps is not None else set(all_available)
        test_programs.append(("test", name, pkg_dir, root_rel, deps))

    # Build task graph: libraries -> tests/programs.
    # Nodes are identified by ("rlib", name), ("test", name), ("program", name).
    crate_dirs = dict(crate_list)
    waiting = {}  # node -> remaining dependency nodes
    dependents = {}  # node -> list of dependent nodes
    node_meta = {}

    def add_node(node, dep_nodes, prio, fn):
        waiting[node] = set(dep_nodes)
        for d in dep_nodes:
            dependents.setdefault(d, []).append(node)
        node_meta[node] = (prio, fn)

    lib_names = {c for c, _ in crate_list}
    for idx, (name, pkg_dir) in enumerate(crate_list):
        deps = dep_map[name]
        dep_nodes = {("rlib", d) for d in deps if d in lib_names}
        closure = transitive_closure(deps, dep_map)

        def make_lib_fn(n=name, pd=pkg_dir, ds=deps, cl=closure):
            target = out_dir / f"lib{n}.rlib"
            return lambda: builder.compile_one("rlib", n, pd, "src/stock.rs", ds, cl, args.lib_flag, target)

        # Higher priority (lower number) for libraries that unblock slow tests or many dependents.
        add_node(("rlib", name), dep_nodes, (0, idx), make_lib_fn())

        if args.tests:
            tdeps = test_dep_map[name]
            tdep_nodes = {("rlib", d) for d in tdeps if d in lib_names}
            tclosure = transitive_closure(tdeps, dep_map)
            test_name = f"{name}_tests"
            test_path = out_dir / (test_name + builder.exe_suffix())

            def make_test_fn(tn=test_name, pd=pkg_dir, ds=tdeps, cl=tclosure, tp=test_path):
                def run():
                    builder.compile_one("test", tn, pd, "src/stock.rs", ds, cl, [], tp)
                    run_test_binary(tp)
                return run

            # Schedule slow test suites immediately once their deps are ready.
            prio = (1, SLOW_TESTS.get(name, 100 + idx))
            add_node(("test", test_name), tdep_nodes, prio, make_test_fn())

    for idx, (kind, name, pkg_dir, root_rel, deps) in enumerate(programs):
        dep_nodes = {("rlib", d) for d in deps if d in lib_names}
        closure = transitive_closure(deps, dep_map)
        target = out_dir / (name + builder.exe_suffix())

        def make_prog_fn(n=name, pd=pkg_dir, rr=root_rel, ds=deps, cl=closure, tp=target):
            return lambda: builder.compile_one("program", n, pd, rr, ds, cl, [], tp)

        add_node(("program", name), dep_nodes, (2, idx), make_prog_fn())

    if args.tests:
        for idx, (kind, name, pkg_dir, root_rel, deps) in enumerate(test_programs):
            dep_nodes = {("rlib", d) for d in deps if d in lib_names}
            closure = transitive_closure(deps, dep_map)
            target = out_dir / (name + builder.exe_suffix())

            def make_tprog_fn(n=name, pd=pkg_dir, rr=root_rel, ds=deps, cl=closure, tp=target):
                def run():
                    builder.compile_one("test", n, pd, rr, ds, cl, [], tp)
                    run_test_binary(tp)
                return run

            add_node(("test", name), dep_nodes, (1, 50 + idx), make_tprog_fn())

    # Execute DAG with priority queue.
    ready = []
    for node, deps in list(waiting.items()):
        if not deps:
            heapq.heappush(ready, (node_meta[node][0], node))
            del waiting[node]

    running = {}
    failed = None
    with concurrent.futures.ThreadPoolExecutor(max_workers=builder.jobs) as pool:
        while (ready or running) and failed is None:
            while ready and len(running) < builder.jobs:
                _, node = heapq.heappop(ready)
                fut = pool.submit(node_meta[node][1])
                running[fut] = node
            done, _ = concurrent.futures.wait(running, return_when=concurrent.futures.FIRST_COMPLETED)
            for fut in done:
                node = running.pop(fut)
                try:
                    fut.result()
                except Exception as exc:
                    failed = exc
                    break
                for nxt in dependents.get(node, ()):
                    if nxt in waiting:
                        waiting[nxt].discard(node)
                        if not waiting[nxt]:
                            heapq.heappush(ready, (node_meta[nxt][0], nxt))
                            del waiting[nxt]
        for fut in running:
            fut.cancel()

    if failed is not None:
        print(f"stock_build: {failed}", file=sys.stderr)
        return 1
    if waiting:
        print(f"stock_build: dependency cycle involving {sorted(waiting)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

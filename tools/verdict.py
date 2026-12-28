#!/usr/bin/python3 -I
"""Shows whether one or more programs come out of an unconditional verdict at full optimisation.

    verdict.py [//PACKAGE:NAME]...     the default is //simlab

A green build doesn't show it: a target with `proved = False` builds green too. So this builds all given targets
in one call, asks Bazel in one query which step writes each program, and fails unless that step only copies what
`rattle verdict -O3` wrote, with no assumption.
"""
import json, subprocess, sys
from pathlib import Path

top = Path(__file__).resolve().parents[1]
targets = sys.argv[1:] or ["//simlab"]
rbuild = str(top / "tools/rbuild")
failed = False


def check(what, ok, note=""):
    global failed
    failed |= not ok
    print(f"  {'ok  ' if ok else 'FAIL'}  {what}{'  ' + note if note else ''}")


build = subprocess.run([rbuild, "build", *targets], cwd=top, text=True, capture_output=True)
build_output = build.stderr + build.stdout
is_conditional = "this verdict is conditional" in build_output

deps_expr = " + ".join(f"deps({target})" for target in targets)
query = f'mnemonic("Rattle.*", {deps_expr})'
out = subprocess.run([rbuild, "aquery", "--output=jsonproto", query], cwd=top, text=True, capture_output=True)
if out.returncode != 0:
    check("aquery succeeds", False, f"exit {out.returncode}: {out.stderr.strip()}")
    sys.exit(1)

graph = json.loads(out.stdout)
paths = {p["id"]: p for p in graph.get("pathFragments", [])}
artifacts = {a["id"]: a["pathFragmentId"] for a in graph.get("artifacts", [])}


def path(artifact):
    parts, at = [], artifacts[artifact]
    while at:
        parts.append(paths[at]["label"])
        at = paths[at].get("parentId")
    return "/".join(reversed(parts))


by_output = {}
for action in graph.get("actions", []):
    for output_id in action.get("outputIds", []):
        by_output[path(output_id)] = action


def writer(suffix):
    for out_path, action in by_output.items():
        if out_path.endswith(suffix):
            return action
    return None


for target in targets:
    package, _, name = target.removeprefix("//").partition(":")
    name = name or package.rsplit("/", 1)[-1]
    print(target)
    check("builds", build.returncode == 0, f"exit {build.returncode}")
    check("names no assumption", not is_conditional)
    program = f"/bin/{package}/{name}"
    publish, verdict = writer(program), writer(program + ".verdict")
    words = publish["arguments"] if publish else []
    check("the program is a copy of the verdict's output",
          len(words) > 4 and words[2:3] == ['cp "$1" "$2"'] and words[4].endswith(program + ".verdict"),
          publish["mnemonic"] if publish else "nothing writes it")
    words = verdict["arguments"] if verdict else []
    check("`rattle verdict` wrote that", words[1:2] == ["verdict"])
    check("at full optimisation", "-O3" in words)
    for flag in ("--unproved", "--axiom", "--image"):
        check(f"without {flag}", bool(words) and not any(w.split("=")[0] == flag for w in words))
sys.exit(failed)

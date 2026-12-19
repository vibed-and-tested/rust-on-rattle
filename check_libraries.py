"""Puts 20 real Rust libraries, unchanged, through Rattle. Needs RATTLE_HOME, cargo and hiss.

For each: does Rattle compile it, does a small program that uses it print what rustc's does, and is the
whole thing proved? "Proved" means that the compiler's verdict step passed for that program, over the whole
library. hiss also proves a library's own #[cfg(test)] code, which often needs other packages. A failure
there is shown in its own column and doesn't count against the library.
"""
import json, os, pathlib, re, shutil, subprocess, sys, time

here = pathlib.Path(__file__).parent / "libraries"
work, logs = here / "work", here / "work/logs"
shutil.rmtree(work, ignore_errors=True)
logs.mkdir(parents=True)


def run(args, cwd, log=None, limit=2400):
    try:
        p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=limit)
        status, text = p.returncode, p.stdout.decode(errors="replace")
    except subprocess.TimeoutExpired as e:
        status, text = "timeout", (e.stdout or b"").decode(errors="replace")
    if log:
        (logs / log).write_text(text)
    return status, text


def toml(value):
    return json.dumps(value)


assert run(["cargo", "build", "--locked"], here)[0] == 0
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=here))
features = {n["id"]: n["features"] for n in meta["resolve"]["nodes"]}
rows = []
for p in sorted(meta["packages"], key=lambda p: p["name"]):
    if p["source"] is None:
        continue
    lib = next(t for t in p["targets"] if "lib" in t["kind"])
    name = lib["name"].replace("-", "_")
    root = pathlib.Path(lib["src_path"])
    app, dep = work / name, work / name / "lib"
    shutil.copytree(pathlib.Path(p["manifest_path"]).parent, dep)
    if root.parent.name != "src":  # fnv keeps lib.rs beside its manifest, where hiss doesn't look.
        (dep / "src").mkdir()
        shutil.move(dep / root.name, dep / "src/lib.rs")
    v = p["version"].split("+")[0].split(".")
    env = {"CARGO_PKG_VERSION": p["version"], "CARGO_PKG_NAME": p["name"],
           "CARGO_PKG_VERSION_MAJOR": v[0], "CARGO_PKG_VERSION_MINOR": v[1], "CARGO_PKG_VERSION_PATCH": v[2]}
    (dep / "Hiss.toml").write_text(
        f'[package]\nname = "{name}"\nkind = "lib"\n\n[dependencies]\nstd = {{ toolchain = true }}\n\n[build]\n'
        f'edition = "{lib["edition"]}"\nconst-eval = true\nfeatures = {toml(features[p["id"]])}\n'
        f'env = {{ {", ".join(f"{k} = {toml(x)}" for k, x in env.items())} }}\n')
    (app / "src").mkdir()
    shutil.copy(here / f"src/bin/{name}.rs", app / "src/main.rs")
    (app / "Hiss.toml").write_text(
        f'[package]\nname = "use_{name}"\nkind = "bin"\n\n[dependencies]\nstd = {{ toolchain = true }}\n'
        f'{name} = {{ path = "lib" }}\n\n[build]\nedition = "2021"\nconst-eval = true\n')

    want = subprocess.check_output([here / f"target/debug/{name}"]).decode()
    start = time.time()
    status, text = run(["hiss", "build", "--unproved", "-j", "2"], app, f"{name}.build.log")
    compiles, same, proved, tests = status == 0, None, None, None
    if compiles:
        program = app / f"target/dev/use_{name}"
        same = program.exists() and run([program], app, limit=20)[1] == want
        status, text = run(["hiss", "prove", "-j", "2"], app, f"{name}.prove.log")
        # hiss publishes the program only from a verdict step that passed.
        proved = f"Publishing use_{name} (publish)" in text
        tests = status == 0 and "result: PROVED" in text
        # Errors about the library itself, without those from steps on its tests.
        text = re.sub(r"--- output of the \w+ step of `\w+\.tests`.*?--- end of output ---", "", text, flags=re.S)
    errors = [e for e in re.findall(r"^error(?:\[[^\]]*\])?: (.*)", text, re.M) if not e.startswith("the ")]
    rows.append(dict(name=p["name"], version=p["version"], compiles=compiles, same=same, proved=proved, tests=tests,
                     status=status, errors=len(errors), first=errors[0][:200] if errors else "",
                     seconds=round(time.time() - start)))
    print(json.dumps(rows[-1]), flush=True)

yes = {True: "yes", False: "no", None: "-"}
table = ["| Library | Compiles | Same output | Proved | Its tests too | Errors | First error | Time |", "|---|---|---|---|---|---|---|---|"]
for r in rows:
    first = r["first"].replace("|", "\\|")
    table.append(f'| {r["name"]} {r["version"]} | {yes[r["compiles"]]} | {yes[r["same"]]} | {yes[r["proved"]]} | {yes[r["tests"]]} '
                 f'| {r["errors"]} | {first} | {r["seconds"]}s |')
count = lambda k: sum(bool(r[k]) for r in rows)
table.append(f'\n{len(rows)} libraries: {count("compiles")} compile, {count("same")} print the same, {count("proved")} proved.')
print("\n".join(table))
if "GITHUB_STEP_SUMMARY" in os.environ:
    open(os.environ["GITHUB_STEP_SUMMARY"], "a").write("\n".join(table) + "\n")
for r in rows:
    if not r["proved"]:
        kind = "prove" if r["compiles"] else "build"
        print(f'\n=== {r["name"]} ({kind}, {r["status"]})\n' + (logs / f'{r["name"].replace("-", "_")}.{kind}.log').read_text()[:3500])

# The README quotes expected.json, so a change in either direction has to be noticed.
def outcome(r):
    if not r["compiles"]:
        return "does not compile"
    if not r["same"]:
        return "wrong output"
    return "proved" if r["proved"] else "compiles"


got = {f'{r["name"]} {r["version"]}': outcome(r) for r in rows}
expected = json.loads((here.parent / "expected.json").read_text())
changed = {k: (expected.get(k), got.get(k)) for k in expected.keys() | got.keys() if expected.get(k) != got.get(k)}
for k, (old, new) in sorted(changed.items()):
    print(f"::error::{k} was '{old}', now '{new}'")
sys.exit(1 if changed else 0)

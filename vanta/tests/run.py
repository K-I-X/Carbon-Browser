"""run.py <VANTA.exe> [2/4] [part of a test's name]: runs every test in the test_*.py files here, each with a fresh VANTA. 2/4 runs only the
second of four equal parts, so that four computers can share them."""
import importlib, inspect, pathlib, re, subprocess, sys, time, traceback

from vanta import Vanta, first_start

exe, only = sys.argv[1], sys.argv[2:]
part, parts = map(int, only.pop(0).split("/")) if only and re.fullmatch(r"\d+/\d+", only[0]) else (1, 1)
assert 1 <= part <= parts
failed = []
found = -1

first_start(exe)
for file in sorted(pathlib.Path(__file__).parent.glob("test_*.py")):
    module = importlib.import_module(file.stem)
    for name, test in inspect.getmembers(module, inspect.isfunction):
        if not name.startswith("test_") or test.__module__ != module.__name__ or only and not any(piece in name for piece in only):
            continue
        found += 1
        if found % parts != part - 1:
            continue
        start = time.time()
        v = None
        try:
            if "v" in inspect.signature(test).parameters:
                with Vanta(exe, name=name) as v:
                    test(v)
            else:
                test(exe)
            print(f"ok    {name} ({time.time() - start:.1f} s)", flush=True)
        except BaseException as error:
            if isinstance(error, KeyboardInterrupt):
                raise
            failed.append(name)
            print(f"BAD   {name} ({time.time() - start:.1f} s): {error}", flush=True)
            print("      " + "      ".join(traceback.format_exc().splitlines(True)[-7:]), flush=True)
            if v:
                # Without the lines of a panic's stack that are Windows' own.
                lines = [l for l in v.log.splitlines() if not re.match(r"\s+(\d+: (?!vanta|VANTA)|at )", l)]
                print("      errors.log: " + "\n      ".join(lines[-40:]), flush=True)
                top = "Get-Process | Sort-Object CPU -Descending | Select-Object -First 8 | ForEach-Object { '{0} {1:n0}s {2:n0}MB' -f $_.Name, $_.CPU, ($_.WS / 1MB) }"
                busy = subprocess.run(["powershell", "-NoProfile", "-Command", top], capture_output=True, text=True).stdout.split("\n")
                print("      the computer's busiest programs: " + ", ".join(filter(None, map(str.strip, busy))), flush=True)
                print("      " + v.last.replace("\n", "\n      "), flush=True)
print(f"\n{len(failed)} failed{': ' + ', '.join(failed) if failed else ''}")
sys.exit(bool(failed))

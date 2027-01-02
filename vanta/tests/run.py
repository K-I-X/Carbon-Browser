"""run.py <VANTA.exe> [part of a test's name]: runs every test in the test_*.py files here, each with a fresh VANTA."""
import importlib, inspect, pathlib, re, sys, time, traceback

from vanta import Vanta, until

exe, only = sys.argv[1], sys.argv[2:]
failed = []

# Nobody has used the browser engine on this machine yet, and its very first start takes longer than any later one.
start = time.time()
with Vanta(exe) as v:
    until("the first start of all", lambda: v.window()["ready"], 120)
print(f"The engine's first start on this machine: {time.time() - start:.1f} s", flush=True)
for file in sorted(pathlib.Path(__file__).parent.glob("test_*.py")):
    module = importlib.import_module(file.stem)
    for name, test in inspect.getmembers(module, inspect.isfunction):
        if not name.startswith("test_") or test.__module__ != module.__name__ or only and not any(part in name for part in only):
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
                print("      errors.log: " + "\n      ".join(lines[-25:]), flush=True)
print(f"\n{len(failed)} failed{': ' + ', '.join(failed) if failed else ''}")
sys.exit(bool(failed))

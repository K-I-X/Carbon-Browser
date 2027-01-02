"""run.py <VANTA.exe> [part of a test's name]: runs every test in the test_*.py files here, each with a fresh VANTA."""
import importlib, inspect, pathlib, sys, time, traceback

from vanta import Vanta

exe, only = sys.argv[1], sys.argv[2:]
failed = []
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
                print("      errors.log: " + "\n      ".join(v.log.splitlines()[-12:]), flush=True)
print(f"\n{len(failed)} failed{': ' + ', '.join(failed) if failed else ''}")
sys.exit(bool(failed))

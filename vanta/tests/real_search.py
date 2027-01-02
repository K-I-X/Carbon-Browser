"""real_search.py <VANTA.exe with qa> <folder with vanta-index.db>: searches with the index as it was really built and with the real
sources, and tells what came. It is no judge of the order; it fails when a search breaks or nothing at all comes."""
import pathlib, sys, time

from test_search import BOOT, LINKS, finished, how_long
from vanta import Vanta, first_start, press, until, write

exe, index = sys.argv[1], pathlib.Path(sys.argv[2]).resolve() / "vanta-index.db"
if not index.exists():
    print("There is no index from a successful run of VANTA Search, so nothing was tried.")
    sys.exit()
WORDS = ["kuwait towers", "أبراج الكويت", "css center a div", "weather kuwait", "python read file", "kuwait twoers"]
FOUND = f"""{LINKS}.slice(0, 5).map(e => {{ const row = e.closest('[data-block]') ?? e
    return e.innerText + '  <' + e.href + '>  ' + [...row.querySelectorAll('.s-from > .s-meta')].map(m => m.innerText).join(', ') }})"""
# Results, and what is more than a result: an answer, a card, what a thing is.
SHOWN = "document.querySelectorAll('[data-result], [data-is=answer], [data-is=card], [data-is=about]').length"
failed = []

first_start(exe)
with Vanta(exe, name="real-search") as v:
    until("it is ready", lambda: v.window()["ready"])
    v.ask("search", index=str(index), documents=[], site="")
    for n, words in enumerate(WORDS):
        v.click_ui('[aria-label="Address"]')
        press("ctrl+a")
        write(words)
        before = v.page("performance.timeOrigin") if n else 0
        start = time.time()
        press("enter")
        try:
            until("something is found", lambda: v.tab()["url"].startswith("vanta://search/?q=") and v.page("performance.timeOrigin") != before and v.page(SHOWN), 20)
            took = time.time() - start
            until("everybody was heard", lambda: finished(v), 20)
        except Exception as error:
            failed.append(words)
            print(f"\nBAD   {words}: {error}", flush=True)
            v.shot(f"real-{n + 1}")
            continue
        busy = v.page("new Promise(done => { new PerformanceObserver(l => done(l.getEntries().map(t => [Math.round(t.startTime), Math.round(t.duration)]))).observe({ type: 'longtask', buffered: true }); setTimeout(() => done([]), 500) })")
        print(f"\n{words}: the first after {took * 1000:.0f} ms from Enter ({how_long(v)}, {v.page(BOOT + '.results?.items.length ?? 0')} results in its first frame, busy {busy})")
        print("   ", v.page("document.querySelector('.s-status').innerText"))
        for note in v.page("[...document.querySelectorAll('.s-note, [data-is=answer], [data-is=card], [data-is=about]')].map(e => e.innerText.replace(/\\s+/g, ' ').slice(0, 200))"):
            print("    +", note)
        for place, found in enumerate(v.page(FOUND), 1):
            print(f"    {place}.", found)
        print(end="", flush=True)
        v.shot(f"real-{n + 1}")
print(f"\n{len(failed)} of {len(WORDS)} searches failed")
sys.exit(bool(failed))

// The pages with a star, under the glass of the productive page. Nothing stands there while there are none.
import { bookmarks, go, unstar } from "../../address";
import { contextMenu, SiteIcon, tell } from "../../controls";
import { useAttached } from "../../motion";
import { onWallpaper } from "../../wallpaper";

// shortcut: the first eight pages of the bookmarks bar, without its folders; the rest come with the Browser Tools
export const stars = () => bookmarks.value.filter((b) => b.parent === "bar" && b.url).slice(0, 8);

export function Stars({ top }: { top: number }) {
  const ref = useAttached<HTMLElement>(onWallpaper);
  return (
    <nav class="n-stars" aria-label="Favourites" ref={ref} data-ground style={{ top: `${top}px` }}>
      {stars().map((b) => {
        const open = (e: MouseEvent) => void go(b.url!, e.ctrlKey || e.button === 1 ? "background" : "here");
        return (
          <button key={b.id} type="button" data-tip={b.title} onClick={open} onAuxClick={(e) => e.button === 1 && open(e)} onContextMenu={(e) => contextMenu(e, [
            { label: "Open in a new tab", icon: "tab", run: () => void go(b.url!, "tab") }, "-", { label: "Take the star away", icon: "star", run: () => tell(unstar(b)) },
          ], b.title)}>
            <SiteIcon src={b.icon} size={20} /><span class="cut" dir="auto">{b.title || b.url}</span>
          </button>
        );
      })}
    </nav>
  );
}

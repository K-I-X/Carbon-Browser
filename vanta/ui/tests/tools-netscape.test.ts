import assert from "node:assert/strict";
import { test } from "node:test";
import { MOST, read, webAddress, write } from "../src/tools/netscape.ts";

const CHROME = `<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Bookmarks</TITLE><H1>Bookmarks</H1>
<DL><p>
    <DT><H3 ADD_DATE="1" LAST_MODIFIED="2" PERSONAL_TOOLBAR_FOLDER="true">Bookmarks bar</H3>
    <DL><p>
        <DT><A HREF="https://example.com/?a=1&amp;b=2" ADD_DATE="3" ICON="data:image/png;base64,AA>BB">Tom &amp; &lt;b&gt;Jerry&lt;/b&gt; &#39;24</A>
        <DT><H3>الأخبار</H3>
        <DL><p>
            <DT><A HREF='https://ar.example/%D8%A7'>الكويت &#x1F30D;</A>
        </DL><p>
        <DT><A HREF="https://after.example">After the folder</A>
    </DL><p>
    <DT><A HREF="javascript:alert(1)">Bookmarklet</A>
    <DT><A HREF="file:///C:/secret.txt">A file</A>
    <DT><A HREF="chrome://settings">Chrome</A>
    <DT><A HREF="data:text/html,hi">Data</A>
    <DT><A HREF="https://last.example/">Last</A>
</DL><p>`;

test("folders, entities, other alphabets, and only web addresses", () => {
  assert.deepEqual(read(CHROME), {
    bookmarks: 4, folders: 2, left: 4,
    entries: [
      { title: "Bookmarks bar", inside: [
        { title: "Tom & <b>Jerry</b> '24", url: "https://example.com/?a=1&b=2" },
        { title: "الأخبار", inside: [{ title: "الكويت 🌍", url: "https://ar.example/%D8%A7" }] },
        { title: "After the folder", url: "https://after.example/" },
      ] },
      { title: "Last", url: "https://last.example/" },
    ],
  });
});
test("what was written is read again the same", () => {
  const one = (id: string, parent: string | null, title: string, url: string | null = null) => ({ id, parent, title, url, icon: null, tags: [], space: null, added: 1_700_000_000_000 });
  const file = write([one("bar", null, "Bookmarks bar"), one("a", "bar", `"Quotes" & <i>tags</i>`, `https://a.example/?q="x"&y=<z>`), one("f", "bar", "خارجي"), one("b", "f", "b", "https://b.example/"), one("other", null, "Other bookmarks")]);
  assert.ok(!file.includes("<i>"));
  assert.deepEqual(read(file)!.entries, [
    { title: "Bookmarks bar", inside: [{ title: `"Quotes" & <i>tags</i>`, url: "https://a.example/?q=%22x%22&y=%3Cz%3E" }, { title: "خارجي", inside: [{ title: "b", url: "https://b.example/" }] }] },
    { title: "Other bookmarks", inside: [] },
  ]);
});
test("broken and hostile files end, and quickly", () => {
  assert.equal(read("<html><body>Hello</body></html>"), null);
  assert.equal(read(""), null);
  assert.equal(read(`<DL><DT><A HREF="https://never.closed`)!.bookmarks, 1);
  assert.equal(read(`<DL><DT><A HREF=https://plain.example>No quotes`)!.entries[0]!.url, "https://plain.example/");
  const start = Date.now();
  read(`<DL>${`<a href="`.repeat(200_000)}`);
  read(`<DL>${"<h3>x</h3><dl>".repeat(100_000)}`);
  read(`<DL>${"</dl>".repeat(100_000)}<A HREF="https://a.example">a</A>`);
  assert.ok(Date.now() - start < 3000, `${Date.now() - start} ms`);
  const deep = read(`<DL>${"<DT><H3>x</H3><DL>".repeat(200)}<DT><A HREF="https://deep.example">deep</A>`)!;
  let levels = 0;
  for (let at = deep.entries; at[0]?.inside; at = at[0].inside) levels++;
  assert.ok(levels <= MOST.deep + 1 && deep.bookmarks === 1);
  assert.equal(read(`<DL><DT><A HREF="https://a.example">${"y".repeat(5000)}</A>`)!.entries[0]!.title.length, MOST.title);
  // A title can't turn the line around it.
  assert.equal(read(`<DL><DT><A HREF="https://a.example">a\u202eb</A>`)!.entries[0]!.title, "a b");
});
test("web addresses", () => {
  for (const bad of ["javascript:alert(1)", " JAVASCRIPT:alert(1)", "vbscript:x", "vanta://settings", "file:///c:/", "ftp://a.example", "", "a.example", `https://a.example/${"x".repeat(9000)}`]) assert.equal(webAddress(bad), undefined, bad);
  assert.equal(webAddress(" HTTP://A.example "), "http://a.example/");
});

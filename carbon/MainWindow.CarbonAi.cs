namespace Carbon;

// Carbon AI's one-time download (CarbonAi.cs): started in the background at the first start, and again by Install in the
// AI list if it ever failed. Its progress shows on Carbon AI's row and in setup; a message sent meanwhile waits for it.
public partial class MainWindow
{
 async Task PrepareCarbonAi()
 {
  var cli = CarbonAi.Adapter;
  // The server starts now, so the first message is quick. The model list waits for it: both make OpenCode's database the
  // first time, and side by side one of them sometimes failed on it.
  if (CarbonAi.Ready) { _ = Task.Run(CarbonAi.Update); await CarbonAiServer.Ensure(); await LoadAiModels(cli); return; }
  aiStatus[cli.Id] = "installing"; aiSetupLine = ""; PublishAiEverywhere();
  bool ok = await CarbonAi.Install(() => Dispatcher.BeginInvoke(() => { aiSetupLine = CarbonAi.Progress; PublishAiEverywhere(); }));
  aiStatus.Remove(cli.Id); aiSetupLine = "";
  await CheckAi(cli);
  if (!ok) aiError = CarbonAi.Error;
  else { aiError = ""; await CarbonAiServer.Ensure(); aiModels.Remove(cli.Id); await LoadAiModels(cli); await RunPending(); }
  PublishAiEverywhere();
 }
}

// Right-click a page: ask Carbon AI about what you selected, the page, or what to write in the box you're in. It opens the
// side chat with a new chat; the AI already gets the selection and the page in its quick look. Never in private tabs.
public partial class MainWindow
{
 void SetupAskMenu(BrowserTab tab, Microsoft.Web.WebView2.Core.CoreWebView2 core)
 {
  core.ContextMenuRequested += (_, e) => {
   var at = e.ContextMenuTarget;
   if (tab.Private || incognito || !at.PageUri.StartsWith("http", StringComparison.OrdinalIgnoreCase)) return;
   string sel = at.HasSelection ? at.SelectionText.Trim() : "";
   string quote = sel.Length > 2000 ? sel[..2000] + "…" : sel;
   var asks = new List<(string Label, string Prompt)>();
   if (sel.Length > 0) {
    asks.Add(("Explain with Carbon AI", "Explain this simply, from the page I'm on:\n\n" + Quote(quote)));
    asks.Add(("Answer with Carbon AI", "Answer this question from the page I'm on, and show how you got it:\n\n" + Quote(quote)));
   }
   if (at.IsEditable) asks.Add(("Write here with Carbon AI", "Write what belongs in the box my cursor is in on this page, and type it there."));
   if (sel.Length == 0 && !at.IsEditable) asks.Add(("Summarize page with Carbon AI", "Summarize this page: the main points in a few bullets."));
   int place = 0;
   Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItem Item(string label, Func<Task> run)
   {
    var item = core.Environment.CreateContextMenuItem(label, null, Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind.Command);
    item.CustomItemSelected += (_, _) => Dispatcher.BeginInvoke(async () => { if (active == tab) await run(); }); // shortcut: about the tab on screen, which is the one right-clicked
    return item;
   }
   foreach (var (label, prompt) in asks) e.MenuItems.Insert(place++, Item(label, () => AskBeside(prompt)));
   if (sel.Length > 0 && !at.IsEditable) e.MenuItems.Insert(place++, Item("Highlight", () => HighlightSelection(tab, core)));
   if (!at.IsEditable) {
    if (sel.Length == 0) {
     var study = core.Environment.CreateContextMenuItem("Study with Carbon AI", null, Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind.Submenu);
     foreach (var s in Studies) study.Children.Add(Item(s.Label, () => Study(s.Id, "")));
     e.MenuItems.Insert(place++, study);
     e.MenuItems.Insert(place++, Item("Snip and ask", Snip));
    }
    e.MenuItems.Insert(place++, Item("Read aloud", Listen));
   }
   if (place > 0) e.MenuItems.Insert(place, core.Environment.CreateContextMenuItem("", null, Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind.Separator));
  };
 }
}

// Signal Run, the offline page's game (ErrorPages.cs, Assets/offline-game.js): what the page reports when a run ends.
public partial class MainWindow
{
 void SaveOfflineGame(string json)
 {
  try {
   using var doc = System.Text.Json.JsonDocument.Parse(json);
   var r = doc.RootElement; var g = Prefs.OfflineGame;
   int N(string k, int max) => r.TryGetProperty(k, out var v) && v.TryGetInt32(out int n) ? Math.Clamp(n, 0, max) : 0;
   g.Best = Math.Max(g.Best, N("best", 50_000_000)); g.BestDistance = Math.Max(g.BestDistance, N("bestDist", 500_000_000));
   g.Electrons = Math.Max(g.Electrons, N("electrons", 50_000_000)); g.Skin = N("skin", 6);
   g.Mute = r.TryGetProperty("mute", out var m) && m.ValueKind == System.Text.Json.JsonValueKind.True;
   if (r.TryGetProperty("day", out var d) && d.GetString() is { Length: 10 } day) g.Day = day;
   if (r.TryGetProperty("done", out var done) && done.ValueKind == System.Text.Json.JsonValueKind.Array)
    g.Done = [.. done.EnumerateArray().Select(x => x.GetString() ?? "").Where(x => x.Length is > 0 and < 12).Take(10)];
   SaveLater();
  } catch (Exception ex) when (ex is System.Text.Json.JsonException or InvalidOperationException) { }
 }
}

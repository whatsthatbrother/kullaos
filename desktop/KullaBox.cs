// KullaBox for Windows: a WinBox-style connect window that opens the router's KullaBox
// in its own app window (Microsoft Edge app mode, own profile), so it looks exactly like the web UI.
// Build: desktop\build.cmd (uses the C# compiler that ships with Windows; nothing to download)
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Linq;
using System.Net.Sockets;
using System.Windows.Forms;

[assembly: System.Reflection.AssemblyTitle("KullaBox")]
[assembly: System.Reflection.AssemblyProduct("KullaBox")]
[assembly: System.Reflection.AssemblyVersion("1.0.0.0")]

static class KullaBoxApp
{
    static readonly string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "KullaBox");
    static readonly string Recent = Path.Combine(Dir, "recent.txt");
    static readonly Color Brand = Color.FromArgb(245, 124, 44), BrandDark = Color.FromArgb(214, 88, 20), Bg = Color.FromArgb(253, 243, 234);

    [STAThread]
    static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Directory.CreateDirectory(Dir);
        Application.Run(new ConnectForm());
    }

    static List<string> LoadRecent()
    {
        try { return File.ReadAllLines(Recent).Where(l => l.Trim() != "").Distinct().Take(10).ToList(); }
        catch { return new List<string> { "172.20.10.2" }; }
    }

    static void SaveRecent(string a)
    {
        var l = LoadRecent(); l.Remove(a); l.Insert(0, a);
        try { File.WriteAllLines(Recent, l.Take(10)); } catch { }
    }

    static string Edge()
    {
        foreach (var p in new[] {
            Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86) + @"\Microsoft\Edge\Application\msedge.exe",
            Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles) + @"\Microsoft\Edge\Application\msedge.exe" })
            if (File.Exists(p)) return p;
        return null;
    }

    static bool Reachable(string host, int port)
    {
        try { using (var c = new TcpClient()) { var t = c.BeginConnect(host, port, null, null); bool ok = t.AsyncWaitHandle.WaitOne(1500); if (ok) c.EndConnect(t); return ok && c.Connected; } }
        catch { return false; }
    }

    // opens https://address/ (or http) in a KullaBox app window; page = "" or "terminal"
    static string Open(string addr, string page)
    {
        addr = addr.Trim().Replace("https://", "").Replace("http://", "").TrimEnd('/');
        if (addr == "") return "Shkruaj adresën e routerit.";
        string host = addr.Split(':')[0];
        int port;
        string scheme = addr.Contains(":") && int.TryParse(addr.Split(':')[1], out port)
            ? (Reachable(host, port) ? (port == 443 || port == 8443 ? "https" : "http") : null)
            : Reachable(host, 443) ? "https" : Reachable(host, 80) ? "http" : null;
        if (scheme == null) return "Routeri " + addr + " nuk përgjigjet (porta 443/80).";
        string url = scheme + "://" + addr + "/" + (page == "" ? "" : "#" + page);
        string edge = Edge();
        if (edge == null) { Process.Start(url); SaveRecent(addr); return null; }
        var psi = new ProcessStartInfo(edge,
            "--app=\"" + url + "\" --user-data-dir=\"" + Path.Combine(Dir, "profile") + "\" --no-first-run --no-default-browser-check --window-size=1320,860");
        psi.UseShellExecute = false;
        Process.Start(psi);
        SaveRecent(addr);
        return null;
    }

    class ConnectForm : Form
    {
        ComboBox addr; Label status;

        public ConnectForm()
        {
            Text = "KullaBox"; FormBorderStyle = FormBorderStyle.FixedSingle; MaximizeBox = false;
            ClientSize = new Size(440, 300); StartPosition = FormStartPosition.CenterScreen; BackColor = Bg;
            Font = new Font("Segoe UI", 10f);
            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch { }

            var head = new Panel { Dock = DockStyle.Top, Height = 78 };
            head.Paint += (s, e) =>
            {
                using (var b = new LinearGradientBrush(head.ClientRectangle, Brand, BrandDark, 0f)) e.Graphics.FillRectangle(b, head.ClientRectangle);
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                using (var w = new SolidBrush(Color.White)) using (var f = new Font("Segoe UI Semibold", 20f))
                using (var f2 = new Font("Segoe UI", 9.5f)) using (var w2 = new SolidBrush(Color.FromArgb(235, 255, 255, 255)))
                {
                    var r = new Rectangle(20, 18, 42, 42);
                    using (var gp = Round(r, 10)) e.Graphics.FillPath(w, gp);
                    using (var o = new SolidBrush(Brand)) { e.Graphics.FillRectangle(o, 33, 30, 16, 22); e.Graphics.FillRectangle(o, 30, 27, 22, 5); }
                    using (var g = new SolidBrush(Color.White)) e.Graphics.FillRectangle(g, 38, 42, 6, 10);
                    e.Graphics.DrawString("KullaBox", f, w, 72, 12);
                    e.Graphics.DrawString("Lidhu me routerin", f2, w2, 75, 48);
                }
            };
            Controls.Add(head);

            Controls.Add(new Label { Text = "Adresa e routerit", Location = new Point(24, 98), AutoSize = true, ForeColor = Color.FromArgb(110, 90, 75) });
            addr = new ComboBox { Location = new Point(24, 122), Width = 392, Font = new Font("Segoe UI", 12f) };
            addr.Items.AddRange(LoadRecent().ToArray());
            addr.Text = addr.Items.Count > 0 ? (string)addr.Items[0] : "172.20.10.2";
            Controls.Add(addr);

            var connect = Btn("Lidhu", new Point(24, 172), 190, true);
            var term = Btn("Terminal", new Point(226, 172), 190, false);
            Controls.Add(connect); Controls.Add(term);
            status = new Label { Location = new Point(24, 222), Size = new Size(392, 44), ForeColor = Color.FromArgb(150, 60, 40) };
            Controls.Add(status);
            Controls.Add(new Label { Text = "Faqet, menytë dhe përditësimet vijnë nga routeri, si në web.", Location = new Point(24, 268), AutoSize = true, ForeColor = Color.FromArgb(150, 130, 115), Font = new Font("Segoe UI", 8.5f) });

            connect.Click += (s, e) => Go("");
            term.Click += (s, e) => Go("terminal");
            AcceptButton = connect;
        }

        void Go(string page)
        {
            status.ForeColor = Color.FromArgb(110, 90, 75); status.Text = "Duke u lidhur…"; status.Refresh();
            Cursor = Cursors.WaitCursor;
            string err = Open(addr.Text, page);
            Cursor = Cursors.Default;
            if (err != null) { status.ForeColor = Color.FromArgb(180, 50, 30); status.Text = err; return; }
            status.Text = "U hap në dritaren KullaBox.";
            addr.Items.Clear(); addr.Items.AddRange(LoadRecent().ToArray());
        }

        Button Btn(string t, Point p, int w, bool primary)
        {
            var b = new Button { Text = t, Location = p, Size = new Size(w, 40), FlatStyle = FlatStyle.Flat, Cursor = Cursors.Hand,
                Font = new Font("Segoe UI Semibold", 10.5f), BackColor = primary ? Brand : Color.White, ForeColor = primary ? Color.White : BrandDark };
            b.FlatAppearance.BorderColor = Brand; b.FlatAppearance.BorderSize = primary ? 0 : 1;
            b.FlatAppearance.MouseOverBackColor = primary ? BrandDark : Color.FromArgb(255, 236, 220);
            return b;
        }

        static GraphicsPath Round(Rectangle r, int d)
        {
            var g = new GraphicsPath(); int k = d * 2;
            g.AddArc(r.X, r.Y, k, k, 180, 90); g.AddArc(r.Right - k, r.Y, k, k, 270, 90);
            g.AddArc(r.Right - k, r.Bottom - k, k, k, 0, 90); g.AddArc(r.X, r.Bottom - k, k, k, 90, 90); g.CloseFigure();
            return g;
        }
    }
}

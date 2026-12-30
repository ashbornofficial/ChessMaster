using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("ChessMaster Setup")]
[assembly: AssemblyDescription("ChessMaster Windows Installer")]
[assembly: AssemblyCompany("ChessMaster")]
[assembly: AssemblyProduct("ChessMaster")]
[assembly: AssemblyCopyright("Copyright (C) 2026 ChessMaster")]
[assembly: AssemblyVersion("4.0.0.0")]
[assembly: AssemblyFileVersion("4.0.0.0")]

namespace ChessMasterSetup {
    static class Theme {
        public static readonly Color Bg = Color.FromArgb(18, 19, 22);           // #121316
        public static readonly Color Sidebar = Color.FromArgb(21, 23, 27);      // #15171B
        public static readonly Color Surface = Color.FromArgb(24, 26, 31);      // #181A1F
        public static readonly Color SurfaceEl = Color.FromArgb(33, 36, 43);    // #21242B
        public static readonly Color Border = Color.FromArgb(44, 49, 59);       // #2C313B
        public static readonly Color Accent = Color.FromArgb(98, 159, 94);      // #629F5E
        public static readonly Color AccentHover = Color.FromArgb(112, 174, 108);
        public static readonly Color AccentDim = Color.FromArgb(30, 47, 30);    // #1E2F1E
        public static readonly Color TextMain = Color.FromArgb(236, 238, 242);  // #ECEEF2
        public static readonly Color TextMuted = Color.FromArgb(146, 153, 166); // #9299A6
        public static readonly Color TextSub = Color.FromArgb(108, 114, 126);   // #6C727E
        public static readonly Color Danger = Color.FromArgb(212, 97, 94);      // #D4615E
        public static readonly Color DangerHover = Color.FromArgb(190, 74, 72);
        public static readonly Color Ivory = Color.FromArgb(242, 239, 233);     // #F2EFE9
    }

    static class Native {
        [DllImport("dwmapi.dll")]
        public static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        [DllImport("user32.dll")]
        public static extern bool ReleaseCapture();

        [DllImport("user32.dll")]
        public static extern IntPtr SendMessage(IntPtr hWnd, int Msg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        public static extern bool SetProcessDPIAware();

        public const int WM_NCLBUTTONDOWN = 0xA1;
        public const int HTCAPTION = 0x2;
        public const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
        public const int DWMWA_WINDOW_CORNER_PREFERENCE = 33;
        public const int DWMWCP_ROUND = 2;
        public const int DWMWA_BORDER_COLOR = 34;

        public static void ApplyDarkFrame(IntPtr hwnd) {
            try {
                int dark = 1;
                DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, ref dark, sizeof(int));
                int round = DWMWCP_ROUND;
                DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref round, sizeof(int));
                int border = 0x003B312C; // BGR for #2C313B
                DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, ref border, sizeof(int));
            } catch { }
        }
    }

    static class LogoArt {
        public static void DrawRookTile(Graphics g, RectangleF rect) {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            float s = Math.Min(rect.Width, rect.Height);
            float x = rect.X, y = rect.Y;
            float stroke = Math.Max(1f, s * 0.025f);
            float ins = stroke / 2f;
            float w = s - stroke;
            float r = w * 0.21f;

            using (var bgPath = RoundRect(x + ins, y + ins, w, w, r)) {
                using (var bgBrush = new SolidBrush(Color.FromArgb(26, 29, 34)))
                    g.FillPath(bgBrush, bgPath);

                var oldClip = g.Clip;
                g.SetClip(bgPath, CombineMode.Intersect);
                using (var tileBrush = new SolidBrush(Color.FromArgb(100, 82, 122, 78))) {
                    g.FillRectangle(tileBrush, x + s / 2f, y, s / 2f, s / 2f);
                    g.FillRectangle(tileBrush, x, y + s / 2f, s / 2f, s / 2f);
                }
                g.Clip = oldClip;

                using (var borderPen = new Pen(Color.FromArgb(68, 76, 86), stroke))
                    g.DrawPath(borderPen, bgPath);
            }

            PointF[] pts = new PointF[] {
                new PointF(x + s * 0.24f, y + s * 0.82f), new PointF(x + s * 0.76f, y + s * 0.82f),
                new PointF(x + s * 0.76f, y + s * 0.74f), new PointF(x + s * 0.69f, y + s * 0.69f),
                new PointF(x + s * 0.64f, y + s * 0.41f), new PointF(x + s * 0.71f, y + s * 0.34f),
                new PointF(x + s * 0.71f, y + s * 0.20f), new PointF(x + s * 0.60f, y + s * 0.20f),
                new PointF(x + s * 0.60f, y + s * 0.28f), new PointF(x + s * 0.55f, y + s * 0.28f),
                new PointF(x + s * 0.55f, y + s * 0.20f), new PointF(x + s * 0.45f, y + s * 0.20f),
                new PointF(x + s * 0.45f, y + s * 0.28f), new PointF(x + s * 0.40f, y + s * 0.28f),
                new PointF(x + s * 0.40f, y + s * 0.20f), new PointF(x + s * 0.29f, y + s * 0.20f),
                new PointF(x + s * 0.29f, y + s * 0.34f), new PointF(x + s * 0.36f, y + s * 0.41f),
                new PointF(x + s * 0.31f, y + s * 0.69f), new PointF(x + s * 0.24f, y + s * 0.74f)
            };

            using (var rook = new GraphicsPath()) {
                rook.AddPolygon(pts);
                using (var ivory = new SolidBrush(Theme.Ivory))
                    g.FillPath(ivory, rook);

                var oldClip = g.Clip;
                g.SetClip(rook, CombineMode.Intersect);
                using (var shade = new SolidBrush(Color.FromArgb(30, 0, 0, 0)))
                    g.FillRectangle(shade, x + s * 0.50f, y, s * 0.50f, s);
                if (s >= 28f) {
                    using (var collar = new SolidBrush(Color.FromArgb(26, 29, 34)))
                        g.FillRectangle(collar, x + s * 0.30f, y + s * 0.40f, s * 0.40f, Math.Max(1f, s * 0.022f));
                }
                g.Clip = oldClip;
            }
        }

        public static GraphicsPath RoundRect(float x, float y, float w, float h, float r) {
            float d = r * 2f;
            var path = new GraphicsPath();
            if (d <= 0) {
                path.AddRectangle(new RectangleF(x, y, w, h));
                return path;
            }
            path.AddArc(x, y, d, d, 180, 90);
            path.AddArc(x + w - d, y, d, d, 270, 90);
            path.AddArc(x + w - d, y + h - d, d, d, 0, 90);
            path.AddArc(x, y + h - d, d, d, 90, 90);
            path.CloseFigure();
            return path;
        }
    }

    class FlatButton : Control {
        public bool Primary { get; set; }
        public bool Danger { get; set; }
        private int _radius = 6;
        public int Radius { get { return _radius; } set { _radius = value; } }
        private bool _hover;
        private bool _down;

        public FlatButton() {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.StandardClick | ControlStyles.StandardDoubleClick, true);
            Cursor = Cursors.Hand;
            Font = new Font("Segoe UI", 9.5f, FontStyle.Bold);
            Size = new Size(104, 34);
        }

        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; _down = false; Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { if (e.Button == MouseButtons.Left) { _down = true; Invalidate(); } base.OnMouseDown(e); }
        protected override void OnMouseUp(MouseEventArgs e) { _down = false; Invalidate(); base.OnMouseUp(e); }
        protected override void OnEnabledChanged(EventArgs e) { Invalidate(); Cursor = Enabled ? Cursors.Hand : Cursors.Default; base.OnEnabledChanged(e); }

        protected override void OnPaint(PaintEventArgs e) {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            Color bg;
            Color fg;
            Color border;
            if (!Enabled) {
                bg = Theme.SurfaceEl;
                fg = Theme.TextSub;
                border = Theme.Border;
            } else if (Danger) {
                bg = _down ? Color.FromArgb(165, 62, 60) : (_hover ? Theme.DangerHover : Theme.Danger);
                fg = Color.White;
                border = bg;
            } else if (Primary) {
                bg = _down ? Color.FromArgb(80, 134, 77) : (_hover ? Theme.AccentHover : Theme.Accent);
                fg = Color.FromArgb(245, 248, 245);
                border = bg;
            } else {
                bg = _down ? Theme.Surface : (_hover ? Color.FromArgb(42, 46, 54) : Theme.SurfaceEl);
                fg = Theme.TextMain;
                border = Theme.Border;
            }

            using (var path = LogoArt.RoundRect(0.5f, 0.5f, Width - 1.5f, Height - 1.5f, Radius)) {
                using (var br = new SolidBrush(bg)) g.FillPath(br, path);
                using (var pen = new Pen(border, 1f)) g.DrawPath(pen, path);
            }
            TextRenderer.DrawText(g, Text, Font, ClientRectangle, fg,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        }
    }

    class FlatCheck : Control {
        private bool _checked;
        public event EventHandler CheckedChanged;
        public bool Checked {
            get { return _checked; }
            set {
                if (_checked != value) {
                    _checked = value;
                    Invalidate();
                    var handler = CheckedChanged;
                    if (handler != null) handler(this, EventArgs.Empty);
                }
            }
        }
        private bool _hover;

        public FlatCheck() {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw |
                     ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            Cursor = Cursors.Hand;
            Font = new Font("Segoe UI", 9.5f, FontStyle.Regular);
            ForeColor = Theme.TextMain;
            Height = 24;
        }

        protected override void OnClick(EventArgs e) {
            if (Enabled) Checked = !Checked;
            base.OnClick(e);
        }
        protected override void OnMouseEnter(EventArgs e) { _hover = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { _hover = false; Invalidate(); base.OnMouseLeave(e); }

        protected override void OnPaint(PaintEventArgs e) {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            var box = new RectangleF(1f, (Height - 16f) / 2f, 16f, 16f);
            using (var path = LogoArt.RoundRect(box.X, box.Y, box.Width, box.Height, 4f)) {
                Color fill = _checked ? Theme.Accent : (_hover ? Theme.SurfaceEl : Theme.Surface);
                Color border = _checked ? Theme.Accent : (_hover ? Theme.TextSub : Theme.Border);
                using (var br = new SolidBrush(fill)) g.FillPath(br, path);
                using (var pen = new Pen(border, 1f)) g.DrawPath(pen, path);
            }
            if (_checked) {
                using (var pen = new Pen(Color.FromArgb(245, 248, 245), 2f)) {
                    pen.StartCap = LineCap.Round;
                    pen.EndCap = LineCap.Round;
                    pen.LineJoin = LineJoin.Round;
                    g.DrawLines(pen, new PointF[] {
                        new PointF(box.X + 4f, box.Y + 8.3f),
                        new PointF(box.X + 7f, box.Y + 11.4f),
                        new PointF(box.X + 12.2f, box.Y + 5f)
                    });
                }
            }
            var tr = new Rectangle(24, 0, Math.Max(0, Width - 24), Height);
            TextRenderer.DrawText(g, Text, Font, tr, Enabled ? ForeColor : Theme.TextSub,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        }
    }

    class FlatProgressBar : Control {
        private double _value;
        public double Value {
            get { return _value; }
            set {
                double clamped = Math.Max(0, Math.Min(1, value));
                if (Math.Abs(_value - clamped) > 0.0005) {
                    _value = clamped;
                    Invalidate();
                }
            }
        }

        public FlatProgressBar() {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            Height = 10;
        }

        protected override void OnPaint(PaintEventArgs e) {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            using (var track = LogoArt.RoundRect(0, 0, Width - 1, Height - 1, (Height - 1) / 2f)) {
                using (var br = new SolidBrush(Theme.SurfaceEl)) g.FillPath(br, track);
                using (var pen = new Pen(Theme.Border, 1f)) g.DrawPath(pen, track);
            }
            int fw = (int)Math.Round((Width - 2) * _value);
            if (fw >= 4) {
                using (var fill = LogoArt.RoundRect(1, 1, fw, Height - 3, (Height - 3) / 2f)) {
                    using (var br = new SolidBrush(Theme.Accent)) g.FillPath(br, fill);
                }
            }
        }
    }

    class SidebarPanel : Panel {
        public int ActiveStep { get; set; }
        public bool IsUninstall { get; set; }

        public SidebarPanel() {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                     ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
            BackColor = Theme.Sidebar;
        }

        protected override void OnPaint(PaintEventArgs e) {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            // Right 1px divider
            using (var pen = new Pen(Theme.Border, 1f))
                g.DrawLine(pen, Width - 1, 0, Width - 1, Height);

            // Rook logo
            LogoArt.DrawRookTile(g, new RectangleF(24, 30, 50, 50));

            using (var titleFont = new Font("Segoe UI", 14f, FontStyle.Bold))
                TextRenderer.DrawText(g, "ChessMaster", titleFont, new Rectangle(24, 92, Width - 36, 26),
                    Theme.TextMain, TextFormatFlags.Left | TextFormatFlags.NoPadding);

            using (var subFont = new Font("Segoe UI", 8.5f, FontStyle.Regular))
                TextRenderer.DrawText(g, IsUninstall ? "Uninstall Wizard" : "Setup Wizard  •  v4.0", subFont,
                    new Rectangle(24, 118, Width - 36, 20), Theme.TextMuted, TextFormatFlags.Left | TextFormatFlags.NoPadding);

            // Stepper
            string[] steps = IsUninstall
                ? new[] { "Confirm", "Removing", "Complete" }
                : new[] { "Welcome", "Options", "Installing", "Complete" };

            int startY = 176;
            int stepGap = 38;
            using (var stepFont = new Font("Segoe UI", 9.5f, FontStyle.Regular))
            using (var stepBold = new Font("Segoe UI", 9.5f, FontStyle.Bold)) {
                for (int i = 0; i < steps.Length; i++) {
                    int cy = startY + i * stepGap;
                    if (i < steps.Length - 1) {
                        using (var linePen = new Pen(i < ActiveStep ? Theme.Accent : Theme.Border, 1.5f))
                            g.DrawLine(linePen, 31, cy + 9, 31, cy + stepGap - 9);
                    }
                    var dot = new RectangleF(24, cy - 7, 14, 14);
                    if (i < ActiveStep) {
                        using (var br = new SolidBrush(Theme.Accent)) g.FillEllipse(br, dot);
                        using (var chk = new Pen(Color.FromArgb(245, 248, 245), 1.6f)) {
                            chk.StartCap = LineCap.Round; chk.EndCap = LineCap.Round;
                            g.DrawLines(chk, new PointF[] {
                                new PointF(28f, cy + 0.3f), new PointF(30.3f, cy + 2.6f), new PointF(34.2f, cy - 2.2f)
                            });
                        }
                    } else if (i == ActiveStep) {
                        using (var br = new SolidBrush(Theme.AccentDim)) g.FillEllipse(br, dot);
                        using (var pen = new Pen(Theme.Accent, 1.8f)) g.DrawEllipse(pen, dot);
                        using (var br = new SolidBrush(Theme.Accent)) g.FillEllipse(br, 28.5f, cy - 2.5f, 5f, 5f);
                    } else {
                        using (var br = new SolidBrush(Theme.Surface)) g.FillEllipse(br, dot);
                        using (var pen = new Pen(Theme.Border, 1.2f)) g.DrawEllipse(pen, dot);
                    }

                    Color tc = i == ActiveStep ? Theme.TextMain : (i < ActiveStep ? Theme.TextMuted : Theme.TextSub);
                    TextRenderer.DrawText(g, steps[i], i == ActiveStep ? stepBold : stepFont,
                        new Rectangle(48, cy - 10, Width - 58, 20), tc,
                        TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding);
                }
            }

            // Footer
            using (var footFont = new Font("Segoe UI", 8f, FontStyle.Regular))
                TextRenderer.DrawText(g, "Windows x64  •  Offline Ready", footFont,
                    new Rectangle(24, Height - 32, Width - 36, 18), Theme.TextSub,
                    TextFormatFlags.Left | TextFormatFlags.NoPadding);
        }
    }

    static class Payload {
        private static readonly byte[] Magic = Encoding.ASCII.GetBytes("CMINST01");
        public const int TrailerSize = 24; // 8 magic + 8 stubLen + 8 zipLen

        public static bool TryReadTrailer(string exePath, out long stubLen, out long zipLen) {
            stubLen = 0; zipLen = 0;
            try {
                using (var fs = new FileStream(exePath, FileMode.Open, FileAccess.Read, FileShare.Read)) {
                    if (fs.Length < TrailerSize) return false;
                    fs.Seek(-TrailerSize, SeekOrigin.End);
                    var br = new BinaryReader(fs);
                    byte[] magic = br.ReadBytes(8);
                    for (int i = 0; i < 8; i++) if (magic[i] != Magic[i]) return false;
                    stubLen = br.ReadInt64();
                    zipLen = br.ReadInt64();
                    return stubLen > 0 && zipLen > 0 && stubLen + zipLen + TrailerSize == fs.Length;
                }
            } catch {
                return false;
            }
        }
    }

    static class Shortcuts {
        public static void Create(string linkPath, string targetExe, string workDir, string iconPath, string description) {
            try {
                var shellType = Type.GetTypeFromProgID("WScript.Shell");
                dynamic shell = Activator.CreateInstance(shellType);
                dynamic shortcut = shell.CreateShortcut(linkPath);
                shortcut.TargetPath = targetExe;
                shortcut.WorkingDirectory = workDir;
                shortcut.Description = description;
                if (File.Exists(iconPath)) shortcut.IconLocation = iconPath + ",0";
                shortcut.Save();
                Marshal.FinalReleaseComObject(shortcut);
                Marshal.FinalReleaseComObject(shell);
            } catch { }
        }

        public static void TryDelete(string path) {
            try { if (File.Exists(path)) File.Delete(path); } catch { }
        }

        public static string DesktopLink {
            get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "ChessMaster.lnk"); }
        }

        public static string StartMenuLink {
            get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "ChessMaster.lnk"); }
        }
    }

    class SubStream : Stream {
        private readonly Stream _base;
        private readonly long _start;
        private readonly long _length;
        private long _pos;

        public SubStream(Stream baseStream, long start, long length) {
            _base = baseStream;
            _start = start;
            _length = length;
            _base.Seek(_start, SeekOrigin.Begin);
        }

        public override bool CanRead { get { return true; } }
        public override bool CanSeek { get { return true; } }
        public override bool CanWrite { get { return false; } }
        public override long Length { get { return _length; } }
        public override long Position {
            get { return _pos; }
            set { Seek(value, SeekOrigin.Begin); }
        }

        public override int Read(byte[] buffer, int offset, int count) {
            long rem = _length - _pos;
            if (rem <= 0) return 0;
            int toRead = (int)Math.Min(count, rem);
            _base.Seek(_start + _pos, SeekOrigin.Begin);
            int read = _base.Read(buffer, offset, toRead);
            _pos += read;
            return read;
        }

        public override long Seek(long offset, SeekOrigin origin) {
            long target = origin == SeekOrigin.Begin ? offset
                : origin == SeekOrigin.Current ? _pos + offset : _length + offset;
            if (target < 0 || target > _length) throw new IOException("Seek out of bounds");
            _pos = target;
            _base.Seek(_start + _pos, SeekOrigin.Begin);
            return _pos;
        }

        public override void Flush() { }
        public override void SetLength(long value) { throw new NotSupportedException(); }
        public override void Write(byte[] buffer, int offset, int count) { throw new NotSupportedException(); }
    }

    class WizardForm : Form {
        private const string UninstallRegKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\ChessMaster";
        private readonly bool _uninstallMode;
        private readonly string _selfExe;
        private int _step;
        private bool _isWorking;

        private readonly SidebarPanel _sidebar;
        private readonly Panel _content;
        private readonly Panel _footer;
        private readonly FlatButton _btnBack;
        private readonly FlatButton _btnNext;
        private readonly FlatButton _btnCancel;

        // Install options
        private TextBox _pathBox;
        private Label _spaceLabel;
        private FlatCheck _chkLicense;
        private FlatCheck _chkDesktop;
        private FlatCheck _chkStartMenu;
        private FlatCheck _chkStockfish;
        private FlatCheck _chkLaunch;
        private FlatCheck _chkLaunchFinish;
        private FlatCheck _chkRemoveData;

        // Progress UI
        private FlatProgressBar _progressBar;
        private Label _pctLabel;
        private Label _statusLabel;
        private Label _detailLabel;
        private string _installedDir = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "Programs", "ChessMaster");

        public WizardForm(bool uninstallMode) {
            _uninstallMode = uninstallMode;
            _selfExe = Application.ExecutablePath;
            if (_uninstallMode) {
                string dir = Path.GetDirectoryName(_selfExe);
                if (!string.IsNullOrEmpty(dir)) _installedDir = dir;
            }

            FormBorderStyle = FormBorderStyle.None;
            StartPosition = FormStartPosition.CenterScreen;
            ClientSize = new Size(690, 456);
            BackColor = Theme.Bg;
            ForeColor = Theme.TextMain;
            Font = new Font("Segoe UI", 9.5f);
            Text = _uninstallMode ? "Uninstall ChessMaster" : "ChessMaster Setup";
            DoubleBuffered = true;
            try { Icon = Icon.ExtractAssociatedIcon(_selfExe); } catch { }

            // Sidebar
            _sidebar = new SidebarPanel {
                Bounds = new Rectangle(0, 0, 206, 456),
                IsUninstall = _uninstallMode
            };
            _sidebar.MouseDown += DragWindow;
            Controls.Add(_sidebar);

            // Top chrome bar (right side)
            var topBar = new Panel { Bounds = new Rectangle(206, 0, 484, 38), BackColor = Theme.Bg };
            topBar.MouseDown += DragWindow;

            var btnMin = MakeChromeButton("—", new Rectangle(406, 6, 32, 26), () => WindowState = FormWindowState.Minimized, false);
            var btnClose = MakeChromeButton("×", new Rectangle(442, 6, 32, 26), () => { if (!_isWorking) Close(); }, true);
            topBar.Controls.Add(btnMin);
            topBar.Controls.Add(btnClose);
            Controls.Add(topBar);

            // Content panel
            _content = new Panel { Bounds = new Rectangle(206, 38, 484, 356), BackColor = Theme.Bg };
            Controls.Add(_content);

            // Footer bar
            _footer = new Panel { Bounds = new Rectangle(206, 394, 484, 62), BackColor = Theme.Bg };
            _footer.Paint += (s, e) => {
                using (var p = new Pen(Theme.Border, 1f)) e.Graphics.DrawLine(p, 26, 0, _footer.Width - 26, 0);
            };
            _btnCancel = new FlatButton { Text = "Cancel", Bounds = new Rectangle(26, 14, 90, 34) };
            _btnCancel.Click += (s, e) => { if (!_isWorking) Close(); };

            _btnBack = new FlatButton { Text = "Back", Bounds = new Rectangle(252, 14, 94, 34) };
            _btnBack.Click += (s, e) => { if (_step > 0 && !_isWorking) ShowStep(_step - 1); };

            _btnNext = new FlatButton { Text = "Next", Primary = true, Bounds = new Rectangle(354, 14, 104, 34) };
            _btnNext.Click += OnPrimaryAction;

            _footer.Controls.Add(_btnCancel);
            _footer.Controls.Add(_btnBack);
            _footer.Controls.Add(_btnNext);
            Controls.Add(_footer);

            // Outer 1px border
            Paint += (s, e) => {
                using (var p = new Pen(Theme.Border, 1f))
                    e.Graphics.DrawRectangle(p, 0, 0, Width - 1, Height - 1);
            };

            // Persistent option controls
            _chkLicense = new FlatCheck {
                Text = "I accept the MIT License terms for ChessMaster",
                Bounds = new Rectangle(28, 294, 340, 24),
                Checked = false
            };
            _chkLicense.CheckedChanged += (s, e) => {
                if (!_uninstallMode && _step == 0) _btnNext.Enabled = _chkLicense.Checked;
            };
            _chkDesktop = new FlatCheck { Text = "Create Desktop shortcut", Checked = true, Bounds = new Rectangle(28, 174, 380, 24) };
            _chkStartMenu = new FlatCheck { Text = "Add Start Menu shortcut", Checked = true, Bounds = new Rectangle(28, 204, 380, 24) };
            _chkStockfish = new FlatCheck { Text = "Include bundled Stockfish 19 engine (offline)", Checked = true, Bounds = new Rectangle(28, 234, 420, 24) };
            _chkStockfish.CheckedChanged += (s, e) => { if (_spaceLabel != null && _pathBox != null) UpdateDiskSpace(); };
            _chkLaunch = new FlatCheck { Text = "Launch ChessMaster after setup finishes", Checked = true, Bounds = new Rectangle(28, 264, 380, 24) };
            _chkRemoveData = new FlatCheck { Text = "Also remove saved theme & settings", Checked = false, Bounds = new Rectangle(28, 210, 380, 24) };

            ShowStep(0);
        }

        protected override void OnHandleCreated(EventArgs e) {
            base.OnHandleCreated(e);
            Native.ApplyDarkFrame(Handle);
        }

        private void DragWindow(object sender, MouseEventArgs e) {
            if (e.Button == MouseButtons.Left) {
                Native.ReleaseCapture();
                Native.SendMessage(Handle, Native.WM_NCLBUTTONDOWN, (IntPtr)Native.HTCAPTION, IntPtr.Zero);
            }
        }

        private Button MakeChromeButton(string label, Rectangle bounds, Action onClick, bool isClose) {
            var b = new Button {
                Text = label,
                Bounds = bounds,
                FlatStyle = FlatStyle.Flat,
                ForeColor = Theme.TextMuted,
                BackColor = Theme.Bg,
                Font = new Font("Segoe UI", isClose ? 12f : 9f, FontStyle.Regular),
                Cursor = Cursors.Hand,
                TabStop = false
            };
            b.FlatAppearance.BorderSize = 0;
            b.FlatAppearance.MouseOverBackColor = isClose ? Theme.Danger : Theme.SurfaceEl;
            b.FlatAppearance.MouseDownBackColor = isClose ? Theme.DangerHover : Theme.Border;
            b.MouseEnter += (s, e) => { if (isClose) b.ForeColor = Color.White; };
            b.MouseLeave += (s, e) => { b.ForeColor = Theme.TextMuted; };
            b.Click += (s, e) => onClick();
            return b;
        }

        private void ShowStep(int step) {
            _step = step;
            _sidebar.ActiveStep = step;
            _sidebar.Invalidate();
            _content.Controls.Clear();

            if (_uninstallMode) {
                BuildUninstallStep(step);
            } else {
                BuildInstallStep(step);
            }
        }

        private Label MakeHeading(string text, int y = 14) {
            return new Label {
                Text = text,
                Bounds = new Rectangle(28, y, 428, 34),
                Font = new Font("Segoe UI", 17f, FontStyle.Bold),
                ForeColor = Theme.TextMain,
                BackColor = Color.Transparent
            };
        }

        private Label MakeSub(string text, int y = 50, int h = 38) {
            return new Label {
                Text = text,
                Bounds = new Rectangle(28, y, 428, h),
                Font = new Font("Segoe UI", 9.5f),
                ForeColor = Theme.TextMuted,
                BackColor = Color.Transparent
            };
        }

        private Panel MakeInfoCard(string title, string desc, int y) {
            var p = new Panel {
                Bounds = new Rectangle(28, y, 428, 56),
                BackColor = Theme.Surface
            };
            p.Paint += (s, e) => {
                var g = e.Graphics;
                g.SmoothingMode = SmoothingMode.AntiAlias;
                using (var path = LogoArt.RoundRect(0.5f, 0.5f, p.Width - 1.5f, p.Height - 1.5f, 8)) {
                    using (var pen = new Pen(Theme.Border, 1f)) g.DrawPath(pen, path);
                }
                using (var dot = new SolidBrush(Theme.Accent))
                    g.FillRectangle(dot, 14, 16, 3, 24);
            };
            p.Controls.Add(new Label {
                Text = title,
                Bounds = new Rectangle(28, 10, 386, 20),
                Font = new Font("Segoe UI", 9.5f, FontStyle.Bold),
                ForeColor = Theme.TextMain,
                BackColor = Color.Transparent
            });
            p.Controls.Add(new Label {
                Text = desc,
                Bounds = new Rectangle(28, 30, 386, 18),
                Font = new Font("Segoe UI", 8.8f),
                ForeColor = Theme.TextMuted,
                BackColor = Color.Transparent
            });
            return p;
        }

        private void BuildInstallStep(int step) {
            if (step == 0) {
                _content.Controls.Add(MakeHeading("Install ChessMaster"));
                _content.Controls.Add(MakeSub("Offline chess board vision, Stockfish analysis, and coaching tools for Windows."));
                _content.Controls.Add(MakeInfoCard("Stockfish 19 Bundled Offline", "Ready immediately after installation with no extra downloads required.", 98));
                _content.Controls.Add(MakeInfoCard("Fast Board Detection & Overlay", "Local ONNX vision, live hint arrows, threat radar, and fixed layout.", 164));
                _content.Controls.Add(MakeInfoCard("Clean Per-User Setup", "Installs to your user folder with no administrator prompt needed.", 230));
                _content.Controls.Add(_chkLicense);

                var licLink = new LinkLabel {
                    Text = "View License",
                    Bounds = new Rectangle(376, 298, 86, 20),
                    LinkColor = Theme.Accent,
                    ActiveLinkColor = Theme.AccentHover,
                    VisitedLinkColor = Theme.Accent,
                    BackColor = Color.Transparent,
                    Font = new Font("Segoe UI", 8.5f),
                    TextAlign = ContentAlignment.MiddleRight
                };
                licLink.LinkClicked += (s, e) => ShowLicenseDialog();
                _content.Controls.Add(licLink);

                _btnCancel.Visible = true;
                _btnBack.Visible = false;
                _btnNext.Text = "Next";
                _btnNext.Primary = true;
                _btnNext.Danger = false;
                _btnNext.Enabled = _chkLicense.Checked;
            } else if (step == 1) {
                _content.Controls.Add(MakeHeading("Installation Options"));
                _content.Controls.Add(MakeSub("Choose where ChessMaster should be installed and which components to enable."));

                _content.Controls.Add(new Label {
                    Text = "INSTALL LOCATION",
                    Bounds = new Rectangle(28, 92, 200, 16),
                    Font = new Font("Segoe UI", 8f, FontStyle.Bold),
                    ForeColor = Theme.TextSub
                });

                var boxWrap = new Panel { Bounds = new Rectangle(28, 112, 332, 32), BackColor = Theme.Surface };
                boxWrap.Paint += (s, e) => {
                    using (var pen = new Pen(Theme.Border, 1f))
                        e.Graphics.DrawRectangle(pen, 0, 0, boxWrap.Width - 1, boxWrap.Height - 1);
                };
                _pathBox = new TextBox {
                    Text = _installedDir,
                    BorderStyle = BorderStyle.None,
                    BackColor = Theme.Surface,
                    ForeColor = Theme.TextMain,
                    Font = new Font("Segoe UI", 9.2f),
                    Bounds = new Rectangle(9, 7, 314, 18)
                };
                _pathBox.TextChanged += (s, e) => UpdateDiskSpace();
                boxWrap.Controls.Add(_pathBox);
                _content.Controls.Add(boxWrap);

                var btnBrowse = new FlatButton { Text = "Browse...", Bounds = new Rectangle(368, 111, 88, 34), Font = new Font("Segoe UI", 9f, FontStyle.Regular) };
                btnBrowse.Click += (s, e) => {
                    using (var dlg = new FolderBrowserDialog {
                        Description = "Select ChessMaster installation folder",
                        SelectedPath = _pathBox.Text
                    }) {
                        if (dlg.ShowDialog(this) == DialogResult.OK) {
                            string p = dlg.SelectedPath;
                            if (!p.EndsWith("ChessMaster", StringComparison.OrdinalIgnoreCase))
                                p = Path.Combine(p, "ChessMaster");
                            _pathBox.Text = p;
                        }
                    }
                };
                _content.Controls.Add(btnBrowse);

                _spaceLabel = new Label {
                    Bounds = new Rectangle(28, 148, 428, 18),
                    Font = new Font("Segoe UI", 8.4f),
                    ForeColor = Theme.TextMuted
                };
                _content.Controls.Add(_spaceLabel);
                UpdateDiskSpace();

                _content.Controls.Add(_chkDesktop);
                _content.Controls.Add(_chkStartMenu);
                _content.Controls.Add(_chkStockfish);
                _content.Controls.Add(_chkLaunch);

                _btnCancel.Visible = true;
                _btnBack.Visible = true;
                _btnBack.Enabled = true;
                _btnNext.Text = "Install";
                _btnNext.Primary = true;
                _btnNext.Danger = false;
                _btnNext.Enabled = true;
            } else if (step == 2) {
                _content.Controls.Add(MakeHeading("Installing ChessMaster"));
                _content.Controls.Add(MakeSub("Copying application files and configuring shortcuts. This only takes a few seconds."));

                _statusLabel = new Label {
                    Text = "Preparing installation...",
                    Bounds = new Rectangle(28, 134, 340, 22),
                    Font = new Font("Segoe UI", 9.5f, FontStyle.Bold),
                    ForeColor = Theme.TextMain
                };
                _pctLabel = new Label {
                    Text = "0%",
                    Bounds = new Rectangle(372, 134, 84, 22),
                    Font = new Font("Consolas", 9.5f, FontStyle.Bold),
                    ForeColor = Theme.Accent,
                    TextAlign = ContentAlignment.MiddleRight
                };
                _progressBar = new FlatProgressBar { Bounds = new Rectangle(28, 164, 428, 12) };
                _detailLabel = new Label {
                    Text = "",
                    Bounds = new Rectangle(28, 186, 428, 20),
                    Font = new Font("Consolas", 8.5f),
                    ForeColor = Theme.TextMuted
                };
                _content.Controls.Add(_statusLabel);
                _content.Controls.Add(_pctLabel);
                _content.Controls.Add(_progressBar);
                _content.Controls.Add(_detailLabel);

                _btnCancel.Visible = false;
                _btnBack.Visible = false;
                _btnNext.Text = "Installing...";
                _btnNext.Enabled = false;

                StartInstall();
            } else {
                _content.Controls.Add(MakeHeading("Setup Complete"));
                _content.Controls.Add(MakeSub("ChessMaster has been installed and is ready to use."));

                var card = new Panel { Bounds = new Rectangle(28, 108, 428, 92), BackColor = Theme.Surface };
                card.Paint += (s, e) => {
                    var g = e.Graphics;
                    g.SmoothingMode = SmoothingMode.AntiAlias;
                    using (var path = LogoArt.RoundRect(0.5f, 0.5f, card.Width - 1.5f, card.Height - 1.5f, 8))
                    using (var pen = new Pen(Theme.Border, 1f))
                        g.DrawPath(pen, path);

                    using (var br = new SolidBrush(Theme.AccentDim)) g.FillEllipse(br, 20, 26, 40, 40);
                    using (var pen = new Pen(Theme.Accent, 1.8f)) g.DrawEllipse(pen, 20, 26, 40, 40);
                    using (var chk = new Pen(Theme.Accent, 2.4f)) {
                        chk.StartCap = LineCap.Round; chk.EndCap = LineCap.Round; chk.LineJoin = LineJoin.Round;
                        g.DrawLines(chk, new PointF[] {
                            new PointF(31, 46.5f), new PointF(37.5f, 53f), new PointF(50, 39.5f)
                        });
                    }
                };
                card.Controls.Add(new Label {
                    Text = "Installed successfully",
                    Bounds = new Rectangle(76, 22, 336, 22),
                    Font = new Font("Segoe UI", 10.5f, FontStyle.Bold),
                    ForeColor = Theme.TextMain
                });
                card.Controls.Add(new Label {
                    Text = _installedDir,
                    Bounds = new Rectangle(76, 46, 336, 28),
                    Font = new Font("Consolas", 8.5f),
                    ForeColor = Theme.TextMuted
                });
                _content.Controls.Add(card);

                _chkLaunchFinish = new FlatCheck {
                    Text = "Launch ChessMaster now",
                    Checked = _chkLaunch.Checked,
                    Bounds = new Rectangle(28, 224, 300, 24)
                };
                _content.Controls.Add(_chkLaunchFinish);

                _btnCancel.Visible = false;
                _btnBack.Visible = false;
                _btnNext.Text = "Finish";
                _btnNext.Primary = true;
                _btnNext.Enabled = true;
            }
        }

        private void BuildUninstallStep(int step) {
            if (step == 0) {
                _content.Controls.Add(MakeHeading("Uninstall ChessMaster"));
                _content.Controls.Add(MakeSub("This will remove ChessMaster and its shortcuts from your computer."));
                _content.Controls.Add(MakeInfoCard("Installed Location", _installedDir, 114));
                _content.Controls.Add(_chkRemoveData);

                _btnCancel.Visible = true;
                _btnBack.Visible = false;
                _btnNext.Text = "Uninstall";
                _btnNext.Primary = false;
                _btnNext.Danger = true;
                _btnNext.Enabled = true;
            } else if (step == 1) {
                _content.Controls.Add(MakeHeading("Removing ChessMaster"));
                _content.Controls.Add(MakeSub("Cleaning up files, shortcuts, and app registration."));
                _progressBar = new FlatProgressBar { Bounds = new Rectangle(28, 152, 428, 12), Value = 0.5 };
                _statusLabel = new Label {
                    Text = "Removing files...",
                    Bounds = new Rectangle(28, 124, 340, 22),
                    Font = new Font("Segoe UI", 9.5f, FontStyle.Bold),
                    ForeColor = Theme.TextMain
                };
                _content.Controls.Add(_statusLabel);
                _content.Controls.Add(_progressBar);

                _btnCancel.Visible = false;
                _btnBack.Visible = false;
                _btnNext.Text = "Removing...";
                _btnNext.Enabled = false;
                StartUninstall();
            } else {
                _content.Controls.Add(MakeHeading("Uninstall Complete"));
                _content.Controls.Add(MakeSub("ChessMaster has been removed from your system."));
                _btnCancel.Visible = false;
                _btnBack.Visible = false;
                _btnNext.Text = "Close";
                _btnNext.Primary = true;
                _btnNext.Danger = false;
                _btnNext.Enabled = true;
            }
        }

        private void UpdateDiskSpace() {
            try {
                string root = Path.GetPathRoot(Path.GetFullPath(_pathBox.Text));
                var drive = new DriveInfo(root);
                double freeGb = drive.AvailableFreeSpace / (1024.0 * 1024.0 * 1024.0);
                double reqMb = _chkStockfish.Checked ? 145 : 44;
                _spaceLabel.Text = string.Format("Space required: ~{0:0} MB   •   Available on {1}: {2:0.0} GB", reqMb, root.TrimEnd('\\'), freeGb);
                _spaceLabel.ForeColor = freeGb * 1024 < reqMb + 50 ? Theme.Danger : Theme.TextMuted;
            } catch {
                _spaceLabel.Text = "Space required: ~145 MB";
            }
        }

        private void ShowLicenseDialog() {
            using (var dlg = new Form {
                Text = "ChessMaster MIT License",
                Size = new Size(460, 320),
                StartPosition = FormStartPosition.CenterParent,
                BackColor = Theme.Bg,
                ForeColor = Theme.TextMain,
                FormBorderStyle = FormBorderStyle.FixedDialog,
                MaximizeBox = false,
                MinimizeBox = false
            }) {
                Native.ApplyDarkFrame(dlg.Handle);
                var tb = new TextBox {
                    Multiline = true,
                    ReadOnly = true,
                    ScrollBars = ScrollBars.Vertical,
                    BackColor = Theme.Surface,
                    ForeColor = Theme.TextMain,
                    BorderStyle = BorderStyle.FixedSingle,
                    Bounds = new Rectangle(16, 16, 412, 206),
                    Font = new Font("Consolas", 8.5f),
                    Text = "MIT License\r\n\r\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, subject to the following conditions:\r\n\r\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\r\n\r\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED."
                };
                var ok = new FlatButton { Text = "Close", Primary = true, Bounds = new Rectangle(332, 234, 96, 32) };
                ok.Click += (s, e) => dlg.Close();
                dlg.Controls.Add(tb);
                dlg.Controls.Add(ok);
                dlg.ShowDialog(this);
            }
        }

        private void OnPrimaryAction(object sender, EventArgs e) {
            if (_isWorking) return;
            if (_uninstallMode) {
                if (_step == 0) ShowStep(1);
                else Close();
                return;
            }
            if (_step == 0) ShowStep(1);
            else if (_step == 1) {
                string target = _pathBox.Text.Trim();
                if (string.IsNullOrEmpty(target)) return;
                _installedDir = target;
                ShowStep(2);
            } else if (_step == 3) {
                if (_chkLaunchFinish != null && _chkLaunchFinish.Checked) {
                    string exe = Path.Combine(_installedDir, "chessmaster.exe");
                    if (File.Exists(exe)) {
                        try {
                            Process.Start(new ProcessStartInfo(exe) { WorkingDirectory = _installedDir, UseShellExecute = true });
                        } catch { }
                    }
                }
                Close();
            }
        }

        private void SetProgress(double value, string status, string detail) {
            if (IsDisposed) return;
            BeginInvoke((Action)(() => {
                if (_progressBar != null) _progressBar.Value = value;
                if (_pctLabel != null) _pctLabel.Text = string.Format("{0:0}%", value * 100);
                if (_statusLabel != null) _statusLabel.Text = status;
                if (_detailLabel != null) _detailLabel.Text = detail;
            }));
        }

        private void ShowError(string msg) {
            if (IsDisposed) return;
            BeginInvoke((Action)(() => {
                _isWorking = false;
                MessageBox.Show(this, msg, "ChessMaster Setup", MessageBoxButtons.OK, MessageBoxIcon.Error);
                ShowStep(_uninstallMode ? 0 : 1);
            }));
        }

        private void StartInstall() {
            _isWorking = true;
            string dest = _installedDir;
            bool makeDesktop = _chkDesktop.Checked;
            bool makeStart = _chkStartMenu.Checked;
            bool includeStockfish = _chkStockfish.Checked;

            new Thread(() => {
                try {
                    RunInstallCore(_selfExe, dest, makeDesktop, makeStart, includeStockfish, SetProgress);
                    BeginInvoke((Action)(() => {
                        _isWorking = false;
                        ShowStep(3);
                    }));
                } catch (Exception ex) {
                    ShowError("Installation failed:\n" + ex.Message);
                }
            }) { IsBackground = true }.Start();
        }

        private void StartUninstall() {
            _isWorking = true;
            string dir = _installedDir;
            bool removeData = _chkRemoveData.Checked;
            new Thread(() => {
                try {
                    RunUninstallCore(dir, removeData);
                    BeginInvoke((Action)(() => {
                        _isWorking = false;
                        if (_progressBar != null) _progressBar.Value = 1.0;
                        ShowStep(2);
                    }));
                } catch (Exception ex) {
                    ShowError("Uninstall failed:\n" + ex.Message);
                }
            }) { IsBackground = true }.Start();
        }

        public static void RunInstallCore(
            string selfExe,
            string destDir,
            bool createDesktop,
            bool createStartMenu,
            bool includeStockfish,
            Action<double, string, string> progress) {

            long stubLen, zipLen;
            if (!Payload.TryReadTrailer(selfExe, out stubLen, out zipLen)) {
                throw new InvalidOperationException("Installer payload is missing or corrupted.");
            }

            // Close any running ChessMaster process first
            foreach (var proc in Process.GetProcessesByName("chessmaster")) {
                try { proc.Kill(); proc.WaitForExit(2000); } catch { }
            }

            Directory.CreateDirectory(destDir);
            string fullDest = Path.GetFullPath(destDir).TrimEnd(Path.DirectorySeparatorChar) + Path.DirectorySeparatorChar;

            using (var fs = new FileStream(selfExe, FileMode.Open, FileAccess.Read, FileShare.Read))
            using (var sub = new SubStream(fs, stubLen, zipLen))
            using (var zip = new ZipArchive(sub, ZipArchiveMode.Read, false)) {
                var entries = new List<ZipArchiveEntry>();
                long totalBytes = 0;
                foreach (var entry in zip.Entries) {
                    if (string.IsNullOrEmpty(entry.Name)) continue;
                    if (!includeStockfish && entry.Name.Equals("stockfish.exe", StringComparison.OrdinalIgnoreCase)) continue;
                    entries.Add(entry);
                    totalBytes += entry.Length;
                }
                if (totalBytes <= 0) totalBytes = 1;

                byte[] buf = new byte[64 * 1024];
                long doneBytes = 0;
                for (int i = 0; i < entries.Count; i++) {
                    var entry = entries[i];
                    string rel = entry.FullName.Replace('/', Path.DirectorySeparatorChar);
                    string targetPath = Path.GetFullPath(Path.Combine(destDir, rel));
                    if (!targetPath.StartsWith(fullDest, StringComparison.OrdinalIgnoreCase)) continue;

                    Directory.CreateDirectory(Path.GetDirectoryName(targetPath));
                    if (progress != null) {
                        double pct = (double)doneBytes / totalBytes * 0.94;
                        progress(pct, "Extracting " + entry.Name,
                            string.Format("{0} / {1} files   •   {2:0.0} / {3:0.0} MB",
                                i + 1, entries.Count, doneBytes / 1048576.0, totalBytes / 1048576.0));
                    }

                    using (var es = entry.Open())
                    using (var outFs = new FileStream(targetPath, FileMode.Create, FileAccess.Write, FileShare.None)) {
                        int n;
                        while ((n = es.Read(buf, 0, buf.Length)) > 0) {
                            outFs.Write(buf, 0, n);
                            doneBytes += n;
                        }
                    }
                }

                // Write standalone Uninstall.exe (copies only the tiny installer stub, no payload!)
                if (progress != null) progress(0.95, "Creating uninstaller...", "");
                string uninstallExe = Path.Combine(destDir, "Uninstall.exe");
                using (var inStub = new FileStream(selfExe, FileMode.Open, FileAccess.Read, FileShare.Read))
                using (var outStub = new FileStream(uninstallExe, FileMode.Create, FileAccess.Write, FileShare.None)) {
                    long rem = stubLen;
                    while (rem > 0) {
                        int n = inStub.Read(buf, 0, (int)Math.Min(buf.Length, rem));
                        if (n <= 0) break;
                        outStub.Write(buf, 0, n);
                        rem -= n;
                    }
                }

                // Shortcuts
                if (progress != null) progress(0.98, "Creating shortcuts...", "");
                string exePath = Path.Combine(destDir, "chessmaster.exe");
                string iconPath = Path.Combine(destDir, "app_icon.ico");
                if (createDesktop) {
                    Shortcuts.Create(Shortcuts.DesktopLink, exePath, destDir, iconPath, "ChessMaster");
                }
                if (createStartMenu) {
                    Shortcuts.Create(Shortcuts.StartMenuLink, exePath, destDir, iconPath, "ChessMaster");
                }

                // Register in Windows Apps & Features (HKCU — no admin required)
                using (var key = Registry.CurrentUser.CreateSubKey(UninstallRegKey)) {
                    if (key != null) {
                        key.SetValue("DisplayName", "ChessMaster");
                        key.SetValue("DisplayVersion", "4.0.0");
                        key.SetValue("Publisher", "ChessMaster");
                        key.SetValue("DisplayIcon", File.Exists(iconPath) ? iconPath : exePath);
                        key.SetValue("InstallLocation", destDir);
                        key.SetValue("UninstallString", "\"" + uninstallExe + "\" --uninstall");
                        key.SetValue("QuietUninstallString", "\"" + uninstallExe + "\" --uninstall /S");
                        key.SetValue("EstimatedSize", (int)(totalBytes / 1024), RegistryValueKind.DWord);
                        key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                        key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
                    }
                }

                if (progress != null) progress(1.0, "Done", "Installation complete");
            }
        }

        public static void RunUninstallCore(string destDir, bool removeData) {
            foreach (var proc in Process.GetProcessesByName("chessmaster")) {
                try { proc.Kill(); proc.WaitForExit(2000); } catch { }
            }

            Shortcuts.TryDelete(Shortcuts.DesktopLink);
            Shortcuts.TryDelete(Shortcuts.StartMenuLink);
            try { Registry.CurrentUser.DeleteSubKeyTree(UninstallRegKey, false); } catch { }

            if (removeData) {
                string appData = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "ChessMaster");
                try { if (Directory.Exists(appData)) Directory.Delete(appData, true); } catch { }
            }

            if (Directory.Exists(destDir)) {
                // Schedule deferred cleanup so Uninstall.exe itself can exit and be deleted cleanly
                string cmd = string.Format("/C timeout /t 2 /nobreak >nul & rmdir /s /q \"{0}\"", destDir.TrimEnd('\\'));
                try {
                    Process.Start(new ProcessStartInfo("cmd.exe", cmd) {
                        CreateNoWindow = true,
                        UseShellExecute = false,
                        WindowStyle = ProcessWindowStyle.Hidden
                    });
                } catch { }
            }
        }
    }

    static class Program {
        [STAThread]
        static int Main(string[] args) {
            bool uninstall = false;
            bool silent = false;
            string customDir = null;

            foreach (var raw in args) {
                string a = raw.Trim();
                if (a.Equals("--uninstall", StringComparison.OrdinalIgnoreCase) || a.Equals("/uninstall", StringComparison.OrdinalIgnoreCase))
                    uninstall = true;
                else if (a.Equals("/S", StringComparison.OrdinalIgnoreCase) || a.Equals("--silent", StringComparison.OrdinalIgnoreCase))
                    silent = true;
                else if (a.StartsWith("/D=", StringComparison.OrdinalIgnoreCase))
                    customDir = a.Substring(3).Trim('"');
            }

            if (silent) {
                try {
                    if (uninstall) {
                        string dir = customDir ?? Path.GetDirectoryName(Application.ExecutablePath);
                        WizardForm.RunUninstallCore(dir, false);
                    } else {
                        string dir = customDir ?? Path.Combine(
                            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                            "Programs", "ChessMaster");
                        WizardForm.RunInstallCore(Application.ExecutablePath, dir, true, true, true, null);
                    }
                    return 0;
                } catch {
                    return 1;
                }
            }

            Native.SetProcessDPIAware();
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new WizardForm(uninstall));
            return 0;
        }
    }
}

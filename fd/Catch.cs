// A stand-in call app: a window that writes down each shortcut it gets. Compiled as
// zoom.exe, ms-teams.exe and chrome.exe with the window titles those have.
using System; using System.IO; using System.Windows.Forms;
class Catch : Form {
  string log;
  Catch(string title, string file) { Text = title; log = file; KeyPreview = true; Width = 420; Height = 220; StartPosition = FormStartPosition.Manual; Left = 1300; Top = 60; }
  protected override bool ProcessCmdKey(ref Message m, Keys k) {
    Keys key = k & Keys.KeyCode;
    if (key != Keys.ControlKey && key != Keys.ShiftKey && key != Keys.Menu) {
      string s = ((k & Keys.Control) != 0 ? "ctrl+" : "") + ((k & Keys.Alt) != 0 ? "alt+" : "") + ((k & Keys.Shift) != 0 ? "shift+" : "") + key.ToString().ToLower();
      File.AppendAllText(log, s + "\r\n");
    }
    return true;
  }
  [STAThread] static void Main(string[] a) { Application.Run(new Catch(a[0], a[1])); }
}

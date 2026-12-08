// State transitions only: no WinUI substitute or assertion about XAML runtime behavior.
using Quorra.App;

static void Equal(ChromeLayout expected, ChromeLayout actual)
{
    if (actual != expected) throw new InvalidOperationException($"Expected {expected}; got {actual}");
}

var shown = new WindowChrome(true, true, true, true);
var hidden = new WindowChrome(false, false, false, false);
var chrome = new ChromeState();
Equal(new(true, true, true, true, true), chrome.Apply(shown, true));
// HideWindowUI must hide the toggle/status, not a document outline already showing.
Equal(new(true, false, false, true, true), chrome.Apply(shown with { WindowUI = false }, true));
// A toolbar preference cannot hide this host's menu button; there is no toolbar.
Equal(new(true, true, true, true, true), chrome.Apply(shown with { ToolBar = false }, true));
// A document cannot remove the reader's permission controls (ADR 1145).
Equal(new(true, true, true, true, true), chrome.Apply(shown with { MenuBar = false }, true));
Equal(new(false, false, false, false, false), chrome.Apply(hidden, true));
// Repeated hidden updates cannot replace the remembered open preference with forced closure.
Equal(new(false, false, false, false, false), chrome.Apply(hidden, false));
Equal(new(true, true, true, true, true), chrome.Apply(shown, false));
Equal(new(false, false, false, false, false), chrome.Apply(hidden, false));
Equal(new(true, true, true, true, false), chrome.Apply(shown, false));
Console.WriteLine("Chrome mapping: independent preferences and open/closed pane restoration passed.");

// Explicit exit/document requests override saved choice once; later chrome updates preserve the user.
Equal(new(true, true, true, true, true), chrome.Apply(shown, false, 1));
Equal(new(true, true, true, true, false), chrome.Apply(shown, false));
Equal(new(true, true, true, true, false), chrome.Apply(shown, true, -1));
Equal(new(true, true, true, true, true), chrome.Apply(shown, true));

// ADR 5181: the keyboard layout's language, named as the language question offers it. The language
// identifier is the input locale identifier's low word; Windows names the default sort without a
// suffix, and names no language for 0. Windows alone has the two libraries, so elsewhere the
// check is the compile tools/dotnet-check.sh makes.
static void Same(string expected, string actual)
{
    if (actual != expected) throw new InvalidOperationException($"Expected \"{expected}\"; got \"{actual}\"");
}

if (OperatingSystem.IsWindows())
{
    Same("de-AT", KeyboardLanguage.Named(KeyboardLanguage.LanguageOf(unchecked((nint)0x0C070C07))));
    Same("en-US", KeyboardLanguage.Named(0x0409));
    Same("sr-Latn-RS", KeyboardLanguage.Named(0x241A));
    Same(string.Empty, KeyboardLanguage.Named(0));
    string typed = KeyboardLanguage.OfThisThread();
    if (typed.Length == 0) throw new InvalidOperationException("this thread's keyboard layout names no language");
    Console.WriteLine($"Keyboard language: this thread's layout states {typed}.");
}
else
{
    Console.WriteLine("Keyboard language: needs Windows' user32 and kernel32; compiled, not run, on this host.");
}

// The language the person types in, as Windows states it: the active keyboard layout's, offered as
// the starting answer to the library's language question (ADRs 5125, 5181).

using System.Runtime.InteropServices;

namespace Quorra.App;

/// <summary>The input language of the calling thread's keyboard layout, as a locale name.</summary>
internal static partial class KeyboardLanguage
{
    /// <summary>LOCALE_NAME_MAX_LENGTH, with its terminating null.</summary>
    private const int NameCapacity = 85;

    /// <summary>
    /// GetKeyboardLayout: the input locale identifier of a thread's active layout, whose low word
    /// is the language identifier of the input language (Microsoft Learn, "GetKeyboardLayout
    /// function (winuser.h)"). Thread 0 is the calling thread.
    /// </summary>
    [LibraryImport("user32.dll")]
    private static partial nint GetKeyboardLayout(uint thread);

    /// <summary>
    /// LCIDToLocaleName: the locale name of a locale identifier, such as de-AT, and 0 where it
    /// names none (Microsoft Learn, "LCIDToLocaleName function (winnls.h)").
    /// </summary>
    // The name is written as UTF-16, so a char is a WCHAR.
    [LibraryImport("kernel32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static partial int LCIDToLocaleName(uint locale, [Out] char[] name, int capacity, uint flags);

    /// <summary>
    /// What the keyboard layout states text is entered in, or the empty text where Windows names
    /// none. Read on the thread that owns the window and receives its keystrokes, which is the one
    /// a dialogue is shown on, and only when the question is put: the layout is the thread's and
    /// changes while the window is open, so it is never read at launch (ADR 5181).
    /// </summary>
    internal static string OfThisThread() => Named(LanguageOf(GetKeyboardLayout(0)));

    /// <summary>The language identifier an input locale identifier holds in its low word.</summary>
    internal static uint LanguageOf(nint inputLocale) => (uint)(inputLocale & 0xFFFF);

    /// <summary>
    /// The locale name of a language identifier: its default sort, so the name carries no sort
    /// suffix, and the empty text where Windows names none.
    /// </summary>
    internal static string Named(uint language)
    {
        if (language == 0) return string.Empty;
        var name = new char[NameCapacity];
        int written = LCIDToLocaleName(language, name, name.Length, 0);
        // The count includes the terminating null; 0 is a failure.
        return written > 1 ? new string(name, 0, written - 1) : string.Empty;
    }
}

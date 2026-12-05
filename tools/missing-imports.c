/* Names each import of a Windows image that this process cannot resolve (ADR 4641).
 *
 * The loader stops a program whose import it cannot resolve with STATUS_DLL_NOT_FOUND or
 * STATUS_ENTRYPOINT_NOT_FOUND and says no name, and on a runner there is no window to show its
 * message in. This program reads the import table of every image it is given -- the failing
 * program and the libraries beside it -- and for each imported library and function says whether
 * this process finds it. Compiled and run the way the failing program was, without a manifest and
 * from the same directory, it searches as that program's loader did, an activation context's
 * choice of `comctl32` included; it reads one level, the images it is given, because the system's
 * own libraries resolve each other.
 *
 *   missing-imports <image>...
 *
 * Exit status: 0 where every import was found, 1 where one was not, 2 where an image could not be
 * read. */

#include <stdio.h>
#include <windows.h>

/* Every import of `path` checked; the count of those not found, or -1 where it cannot be read. */
static int check(const char *path) {
    /* Mapped as an image so that each RVA is an offset from its base, and never run. */
    HMODULE mapped = LoadLibraryExA(path, NULL, LOAD_LIBRARY_AS_IMAGE_RESOURCE | LOAD_LIBRARY_AS_DATAFILE);
    if (!mapped) {
        printf("%s: not read (error %lu)\n", path, GetLastError());
        return -1;
    }
    /* A handle to a resource mapping carries flags in its low two bits. */
    const BYTE *base = (const BYTE *)((ULONG_PTR)mapped & ~(ULONG_PTR)3);
    const IMAGE_DOS_HEADER *dos = (const IMAGE_DOS_HEADER *)base;
    const IMAGE_NT_HEADERS64 *nt = (const IMAGE_NT_HEADERS64 *)(base + dos->e_lfanew);
    if (dos->e_magic != IMAGE_DOS_SIGNATURE || nt->Signature != IMAGE_NT_SIGNATURE ||
        nt->OptionalHeader.Magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC) {
        printf("%s: not a 64-bit image\n", path);
        FreeLibrary(mapped);
        return -1;
    }
    const IMAGE_DATA_DIRECTORY *directory = &nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    int missing = 0;
    int libraries = 0;
    int functions = 0;
    if (directory->VirtualAddress != 0) {
        const IMAGE_IMPORT_DESCRIPTOR *entry = (const IMAGE_IMPORT_DESCRIPTOR *)(base + directory->VirtualAddress);
        for (; entry->Name != 0; ++entry) {
            const char *library = (const char *)(base + entry->Name);
            ++libraries;
            /* Mapped and its exports read, its own imports left alone. */
            HMODULE found = LoadLibraryExA(library, NULL, DONT_RESOLVE_DLL_REFERENCES);
            if (!found) {
                printf("%s: library not found: %s (error %lu)\n", path, library, GetLastError());
                ++missing;
                continue;
            }
            DWORD names = entry->OriginalFirstThunk != 0 ? entry->OriginalFirstThunk : entry->FirstThunk;
            const IMAGE_THUNK_DATA64 *thunk = (const IMAGE_THUNK_DATA64 *)(base + names);
            for (; thunk->u1.AddressOfData != 0; ++thunk) {
                ++functions;
                if (IMAGE_SNAP_BY_ORDINAL64(thunk->u1.Ordinal)) {
                    WORD ordinal = (WORD)IMAGE_ORDINAL64(thunk->u1.Ordinal);
                    if (!GetProcAddress(found, (LPCSTR)(ULONG_PTR)ordinal)) {
                        printf("%s: entry point not found: %s!#%u\n", path, library, ordinal);
                        ++missing;
                    }
                } else {
                    const IMAGE_IMPORT_BY_NAME *by_name = (const IMAGE_IMPORT_BY_NAME *)(base + thunk->u1.AddressOfData);
                    if (!GetProcAddress(found, (LPCSTR)by_name->Name)) {
                        printf("%s: entry point not found: %s!%s\n", path, library, (const char *)by_name->Name);
                        ++missing;
                    }
                }
            }
        }
    }
    printf("%s: %d libraries, %d functions, %d not found\n", path, libraries, functions, missing);
    FreeLibrary(mapped);
    return missing;
}

int main(int argc, char **argv) {
    int status = 0;
    for (int at = 1; at < argc; ++at) {
        int missing = check(argv[at]);
        if (missing < 0) {
            status = 2;
        } else if (missing > 0 && status == 0) {
            status = 1;
        }
    }
    return status;
}

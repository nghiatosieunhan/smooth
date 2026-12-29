"""Give a built smooth.exe the icon, manifest and version information of the official one.

Usage: python copy-resources.py <official smooth.exe> <built smooth.exe>
"""
import ctypes as c
import sys
from ctypes import wintypes as w

k = c.WinDLL("kernel32", use_last_error=True)
# A resource type or name is a small number or a pointer to text: keep it as a plain pointer.
P = c.c_void_p
TYPES = c.WINFUNCTYPE(w.BOOL, w.HMODULE, P, P)
NAMES = c.WINFUNCTYPE(w.BOOL, w.HMODULE, P, P, P)
LANGS = c.WINFUNCTYPE(w.BOOL, w.HMODULE, P, P, w.WORD, P)
for name, result, args in (
    ("LoadLibraryExW", w.HMODULE, [w.LPCWSTR, w.HANDLE, w.DWORD]),
    ("EnumResourceTypesW", w.BOOL, [w.HMODULE, TYPES, P]),
    ("EnumResourceNamesW", w.BOOL, [w.HMODULE, P, NAMES, P]),
    ("EnumResourceLanguagesW", w.BOOL, [w.HMODULE, P, P, LANGS, P]),
    ("FindResourceExW", w.HANDLE, [w.HMODULE, P, P, w.WORD]),
    ("LoadResource", w.HANDLE, [w.HMODULE, w.HANDLE]),
    ("LockResource", P, [w.HANDLE]),
    ("SizeofResource", w.DWORD, [w.HMODULE, w.HANDLE]),
    ("BeginUpdateResourceW", w.HANDLE, [w.LPCWSTR, w.BOOL]),
    ("UpdateResourceW", w.BOOL, [w.HANDLE, P, P, w.WORD, P, w.DWORD]),
    ("EndUpdateResourceW", w.BOOL, [w.HANDLE, w.BOOL]),
):
    f = getattr(k, name)
    f.restype, f.argtypes = result, args


def keep(value):
    """Text is only valid during the call that gave it, so copy it."""
    return value if value < 0x10000 else c.create_unicode_buffer(c.wstring_at(value))


def pointer(value):
    return P(value) if isinstance(value, int) else c.cast(value, P)


source, target = sys.argv[1], sys.argv[2]
module = k.LoadLibraryExW(source, None, 0x02)  # as data: nothing of it runs
if not module:
    raise c.WinError(c.get_last_error())
found = []
types = []
k.EnumResourceTypesW(module, TYPES(lambda m, t, p: types.append(keep(t)) or True), None)
for t in types:
    names = []
    k.EnumResourceNamesW(module, pointer(t), NAMES(lambda m, t_, n, p: names.append(keep(n)) or True), None)
    for n in names:
        langs = []
        k.EnumResourceLanguagesW(module, pointer(t), pointer(n),
                                 LANGS(lambda m, t_, n_, l, p: langs.append(l) or True), None)
        for lang in langs:
            res = k.FindResourceExW(module, pointer(t), pointer(n), lang)
            data = c.string_at(k.LockResource(k.LoadResource(module, res)), k.SizeofResource(module, res))
            found.append((t, n, lang, data))
if not found:
    raise SystemExit("no resources in the source")

update = k.BeginUpdateResourceW(target, False)
if not update:
    raise c.WinError(c.get_last_error())
for t, n, lang, data in found:
    if not k.UpdateResourceW(update, pointer(t), pointer(n), lang, c.create_string_buffer(data, len(data)), len(data)):
        raise c.WinError(c.get_last_error())
if not k.EndUpdateResourceW(update, False):
    raise c.WinError(c.get_last_error())
print(f"Copied {len(found)} resources (types: {sorted(t for t in types if isinstance(t, int))}).")

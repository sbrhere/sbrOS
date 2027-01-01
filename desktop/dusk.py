"""Change only desktop preferences, with a reversible local snapshot."""
import json
import os
from pathlib import Path
import tempfile
from contextlib import contextmanager

PROFILE = dict(tema="escuro", modo_leve="1", reduzir_transparencia="0",
               vidro_real="0", vidro_fosco="1", dock_opacidade="42",
               genio="1", minimizar_efeito="escala", animar_abertura="0",
               ilha="1", ilha_ia="0", ilha_claude="0")
for name in "tempo relogio calendario mundial sol digital lua notas lembretes musica".split():
    PROFILE[f"widget.{name}.on"] = "0"

def values(data):
    result = {}
    for line in data.decode("utf-8-sig").split("\n"):
        key, sep, value = line.rstrip("\r ").partition("=")
        if sep and key in PROFILE:
            result[key] = value
    return result

def patch(data, changes):
    text = data.decode("utf-8-sig")
    nl = "\r\n" if "\r\n" in text else "\n"
    lines = [s for s in text.splitlines(True) if s.partition("=")[0] not in changes]
    text = "".join(lines)
    if text and not text.endswith("\n"):
        text += nl
    for k, v in changes.items():
        if v is not None:
            if not isinstance(v,str) or "\n" in v or "\r" in v:
                raise ValueError("Invalid preference")
            text += k + "=" + v + nl
    return text.encode("utf-8-sig" if data.startswith(b"\xef\xbb\xbf") else "utf-8")

def atomic(path,data):
    with tempfile.NamedTemporaryFile(dir=path.parent,delete=False) as f:
        tmp = Path(f.name)
        try:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        except Exception:
            f.close()
            tmp.unlink(missing_ok=True)
            raise
    try:
        os.replace(tmp,path)
    finally:
        tmp.unlink(missing_ok=True)

def update(path, restore=False):
    data = path.read_bytes()
    if not data:
        raise ValueError("Empty settings file. Run WacOS first.")
    old = values(data)
    backup = path.with_name("windOS-dusk-original.json")
    if restore:
        saved = json.loads(backup.read_text(encoding="utf8"))
        if not isinstance(saved,dict) or set(saved)!=set(PROFILE):
            raise ValueError("Invalid backup")
        changes = saved
    else:
        changes = PROFILE
        if not backup.exists():
            atomic(backup,json.dumps({k:old.get(k) for k in PROFILE}).encode())
    if any(old.get(k)!=v for k,v in changes.items()):
        result = patch(data,changes)
        if path.read_bytes()!=data:
            raise RuntimeError("Settings changed. Close WacOS and retry.")
        atomic(path,result)
    if restore:
        backup.unlink()

@contextmanager
def locked():
    import ctypes as c
    from ctypes import wintypes as w
    lib = c.WinDLL("kernel32",use_last_error=True)
    lib.CreateMutexW.argtypes = [c.c_void_p,w.BOOL,w.LPCWSTR]
    lib.CreateMutexW.restype = w.HANDLE
    lib.WaitForSingleObject.argtypes = [w.HANDLE,w.DWORD]
    lib.WaitForSingleObject.restype = w.DWORD
    lib.ReleaseMutex.argtypes = lib.CloseHandle.argtypes = [w.HANDLE]
    h = lib.CreateMutexW(None,False,r"Local\WacOS_Ajustes_Lock")
    if not h:
        raise c.WinError(c.get_last_error())
    try:
        if lib.WaitForSingleObject(h,2000) not in (0,128):
            raise RuntimeError("Settings busy. Retry later.")
        try:
            yield
        finally:
            lib.ReleaseMutex(h)
    finally:
        lib.CloseHandle(h)

if __name__=="__main__":
    print("Close WacOS Settings and quit WacOS with Ctrl+Alt+Shift+F12 first.")
    print("Dusk: dark theme, frosted Dock, Island, Scale, no desktop widgets.")
    choice = input("1 Apply   2 Restore original profile keys   Enter Cancel > ").strip()
    if choice in ("1","2"):
        try:
            with locked():
                update(Path(os.environ["APPDATA"])/"Shell"/"ajustes.txt", choice=="2")
            print("Saved. Open WacOS again or sign out and back in.")
        except Exception as error:
            print("Stopped:",error)
            raise SystemExit(1)

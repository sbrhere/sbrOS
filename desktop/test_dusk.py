import tempfile,unittest
from pathlib import Path
from dusk import PROFILE,update,values

class Tests(unittest.TestCase):
    def setUp(self):
        folder=tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path=Path(folder.name)/"ajustes.txt"
    def test_roundtrip(self):
        for enc in ["utf8","utf-8-sig"]:
            data="# test\r\ntema=auto\r\ntema=claro\r\ncustom=سيمو=x".encode(enc)
            self.path.write_bytes(data)
            update(self.path)
            first=self.path.read_bytes()
            self.assertEqual(values(first),PROFILE)
            self.assertIn("custom=سيمو=x",first.decode(enc))
            update(self.path)
            self.assertEqual(first,self.path.read_bytes())
            self.path.write_bytes(first+b"later=1\r\n")
            update(self.path,True)
            self.assertEqual(values(self.path.read_bytes()),{"tema":"claro"})
            self.assertIn(b"later=1",self.path.read_bytes())
    def test_no_backup(self):
        self.path.write_bytes(b"tema=auto")
        with self.assertRaises(FileNotFoundError):
            update(self.path,True)
        self.assertEqual(self.path.read_bytes(),b"tema=auto")
    def test_missing(self):
        with self.assertRaises(FileNotFoundError):
            update(self.path)
        self.assertFalse(self.path.exists())
